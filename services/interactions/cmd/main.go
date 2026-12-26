package main

import (
	"context"
	"crypto/rand"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"log/slog"
	"math"
	"net/http"
	"os"
	"os/signal"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"

	"github.com/golang-jwt/jwt/v5"
	"github.com/nats-io/nats.go"
	"github.com/nats-io/nats.go/jetstream"
	"golang.org/x/oauth2"
	"golang.org/x/oauth2/github"
	"gorm.io/datatypes"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
	"gorm.io/gorm/clause"
)

type ctxKey string

const userKey ctxKey = "user"

type RepoRaw struct {
	ID              int64     `json:"id" gorm:"primaryKey;autoIncrement;column:id"`
	FullName        string    `json:"full_name" gorm:"column:full_name"`
	OwnerAvatarURL  string    `json:"owner_avatar_url" gorm:"column:owner_avatar_url"`
	StargazersCount uint32    `json:"stargazers_count" gorm:"column:stargazers_count"`
	LastParsedAt    time.Time `json:"last_parsed_at" gorm:"column:last_parsed_at"`

	Topics   datatypes.JSON `json:"topics" gorm:"column:topics;type:jsonb"`
	Snippets datatypes.JSON `json:"snippets" gorm:"column:snippets;type:jsonb"`
}

type Snippet struct {
	LangDisplayName string `json:"lang_display_name"`
	LangClientName  string `json:"lang_client_name"`
	Content         string `json:"content"`
	Path            string `json:"path"`
	URL             string `json:"url"`
}

type SnippetLang struct {
	SnippetID      int64  `gorm:"primaryKey"`
	ClientLangName string `gorm:"primaryKey"`
}

type Like struct {
	UserID    int64 `gorm:"primaryKey"`
	SnippetID int64 `gorm:"primaryKey"`
}

type SnippetTotal struct {
	ID                  int64     `gorm:"primaryKey"`
	Likes               int64     `gorm:"not null;default:0"`
	TrendinessLongTerm  float64   `gorm:"not null;default:0"`
	TrendinessShortTerm float64   `gorm:"not null;default:0"`
	UpdatedAt           time.Time `gorm:"autoUpdateTime"`
}

type SnippetTotalPayload struct {
	SnippetID  int64     `json:"snippet_id"`
	LikeCount  int64     `json:"like_count"`
	Trendiness float64   `json:"trendiness"`
	UpdatedAt  time.Time `json:"updated_at"`
}

type Affinity struct {
	UserID         int64     `gorm:"primaryKey"`
	ClientLangName string    `gorm:"primaryKey"`
	Value          float64   `gorm:"not null;default:0"`
	UpdatedAt      time.Time `gorm:"autoUpdateTime"`
}

type attempt struct {
	status string
	jwt    string
	exp    time.Time
}

var (
	mu       sync.Mutex
	attempts = make(map[string]*attempt)
)

var jwtSecret = []byte(os.Getenv("JWT_REFRESH_SECRET"))

type Event struct {
	UserID    int64     `json:"user_id" gorm:"primaryKey"`
	SnippetID int64     `json:"snippet_id" gorm:"primaryKey"`
	Type      string    `json:"type" gorm:"index"`
	ArrivedAt time.Time `json:"arrived_at"`
}

var githubOauthConfig = &oauth2.Config{
	ClientID:     os.Getenv("GITHUB_CLIENT_ID"),
	ClientSecret: os.Getenv("GITHUB_CLIENT_SECRET"),
	RedirectURL:  "http://192.168.88.83/auth/github/callback",
	Scopes:       []string{"read:user"},
	Endpoint:     github.Endpoint,
}

func authMiddleware(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		bearerPfx := "Bearer "
		h := r.Header.Get("Authorization")
		if !strings.HasPrefix(h, bearerPfx) {
			http.Error(w, "missing token", http.StatusUnauthorized)
			return
		}
		raw := strings.TrimPrefix(h, bearerPfx)

		claims := jwt.MapClaims{}
		token, err := jwt.ParseWithClaims(raw, claims,
			func(t *jwt.Token) (any, error) {
				if _, ok := t.Method.(*jwt.SigningMethodHMAC); !ok {
					return nil, fmt.Errorf("unexpected signing method: %v", t.Header["alg"])
				}
				return jwtSecret, nil
			},
			jwt.WithValidMethods([]string{"HS256"}),
			jwt.WithExpirationRequired())

		if err != nil || !token.Valid {
			http.Error(w, "invalid token", http.StatusUnauthorized)
			return
		}

		next.ServeHTTP(w, r.WithContext(context.WithValue(r.Context(), userKey, claims)))
	})
}

func userFrom(r *http.Request) (jwt.MapClaims, bool) {
	c, ok := r.Context().Value(userKey).(jwt.MapClaims)
	return c, ok
}

func handleLike(events jetstream.JetStream) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		claims, ok := userFrom(r)
		if !ok {
			http.Error(w, "no user", http.StatusUnauthorized)
			return
		}

		userIDStr, ok := claims["sub"].(string)
		userID, _ := strconv.ParseInt(userIDStr, 10, 64)

		snippetIDStr := r.URL.Query().Get("snippet")
		snippetID, _ := strconv.ParseInt(snippetIDStr, 10, 64)
		// Validation of userID and snippetID goes here

		event := Event{
			UserID:    userID,
			SnippetID: snippetID,
			Type:      "liked",
			ArrivedAt: time.Now(),
		}

		payload, err := json.Marshal(event)
		if err != nil {
			http.Error(w, "failed to encode event", http.StatusInternalServerError)
			return
		}

		_, err = events.Publish(r.Context(), "interactions.likes", payload)
		if err != nil {
			http.Error(w, "failed to publish event", http.StatusInternalServerError)
			return
		}

		writeJSON(w, http.StatusAccepted, map[string]string{"id": string(userID), "liked": string(snippetID)})
	}
}

func corsMiddleware(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Access-Control-Allow-Origin", "*")
		w.Header().Set("Access-Control-Allow-Methods", "GET, POST, PUT, DELETE, OPTIONS")
		w.Header().Set("Access-Control-Allow-Headers", "Content-Type, Authorization")

		if r.Method == http.MethodOptions {
			w.WriteHeader(http.StatusNoContent)
			return
		}

		next.ServeHTTP(w, r)
	})
}

func handleGitHubStart(w http.ResponseWriter, r *http.Request) {
	b := make([]byte, 32)
	rand.Read(b)
	id := base64.URLEncoding.EncodeToString(b)

	mu.Lock()
	attempts[id] = &attempt{
		status: "pending",
		exp:    time.Now().Add(5 * time.Minute),
	}
	mu.Unlock()

	writeJSON(w, http.StatusOK, map[string]string{
		"id":  id,
		"url": githubOauthConfig.AuthCodeURL(id),
	})
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

// func handleGitHubLogin(w http.ResponseWriter, r *http.Request) {
// 	b := make([]byte, 16)
// 	rand.Read(b)
// 	state := base64.URLEncoding.EncodeToString(b)
//
// 	http.SetCookie(w, &http.Cookie{
// 		Name:     "oauthstate",
// 		Value:    state,
// 		HttpOnly: true,
// 		Path:     "/",
// 		MaxAge:   300,
// 	})
//
// 	url := githubOauthConfig.AuthCodeURL(state)
// 	http.Redirect(w, r, url, http.StatusTemporaryRedirect)
// }

func handleGitHubCallback(w http.ResponseWriter, r *http.Request) {
	q := r.URL.Query()
	if err := q.Get("error"); err != "" {
		http.Error(w, "oauth err: "+err, http.StatusBadRequest)
		return
	}
	// oauthState, err := r.Cookie("oauthstate")
	// if err != nil || r.FormValue("state") != oauthState.Value {
	// 	http.Error(w, "Invalid Oauth state", http.StatusUnauthorized)
	// 	return
	// }

	id := q.Get("state")

	mu.Lock()
	a, ok := attempts[id]
	mu.Unlock()

	if !ok {
		http.Error(w, "unknown state", http.StatusBadRequest)
		return
	}

	code := q.Get("code")
	if code == "" {
		http.Error(w, "missing code", http.StatusBadRequest)
		return
	}

	// code := r.FormValue("code")

	token, err := githubOauthConfig.Exchange(r.Context(), code)
	if err != nil {
		log.Printf("%v", err)
		http.Error(w, "Code exchange failed", http.StatusInternalServerError)
		return
	}

	client := githubOauthConfig.Client(r.Context(), token)
	resp, err := client.Get("https://api.github.com/user")
	if err != nil {
		http.Error(w, "Failed getting user info", http.StatusInternalServerError)
		return
	}
	defer resp.Body.Close()

	// var ghUser struct {
	// 	ID int `json:"id"`
	// }

	var rawData map[string]any

	dec := json.NewDecoder(resp.Body)
	dec.UseNumber()
	dec.Decode(&rawData)

	pretty, _ := json.MarshalIndent(rawData, "", "    ")
	log.Println(string(pretty))

	userIDNum, _ := rawData["id"].(json.Number)
	userID, _ := userIDNum.Int64()

	log.Println(userID)

	signed, err := makeJWT(strconv.FormatInt(userID, 10))
	if err != nil {
		log.Printf("jwt sign failed: %v", err)
		http.Error(w, "sign failed", http.StatusInternalServerError)
		return
	}

	mu.Lock()
	a.jwt, a.status = signed, "done"
	mu.Unlock()

	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	fmt.Fprintf(w, "<!doctype html>Authentication done. You can return to the app.")
}

func handleGitHubStatus(w http.ResponseWriter, r *http.Request) {
	id := r.URL.Query().Get("id")

	mu.Lock()
	a, ok := attempts[id]
	if !ok || time.Now().After(a.exp) {
		delete(attempts, id)
		mu.Unlock()
		writeJSON(w, http.StatusOK, map[string]string{
			"status": "expired",
		})
		return
	}

	if a.status == "done" {
		jwt := a.jwt
		delete(attempts, id)
		mu.Unlock()
		writeJSON(w, http.StatusOK, map[string]string{
			"status": "done",
			"jwt":    jwt,
		})
		return
	}

	mu.Unlock()
	writeJSON(w, http.StatusOK, map[string]string{
		"status": "pending",
	})
}

func makeJWT(id string) (string, error) {
	claims := jwt.MapClaims{
		"sub": id,
		"iat": time.Now().Unix(),
		"exp": time.Now().Add(12 * time.Hour).Unix(),
	}

	return jwt.NewWithClaims(jwt.SigningMethodHS256, claims).SignedString(jwtSecret)
}

func main() {
	logger := slog.New(slog.NewJSONHandler(os.Stdout, nil))

	db, err := gorm.Open(postgres.Open(
		"postgres://user:password@postgres:5432/feed"), &gorm.Config{})
	if err != nil {
		logger.Error("failed to connect to database", "err", err)
		panic(err)
	}

	// db.Migrator().DropTable(&Repo{})
	// db.AutoMigrate(&Repo{})
	db.AutoMigrate(&SnippetLang{})

	brokerClient, err := nats.Connect("nats://nats:4222")
	if err != nil {
		logger.Error("failed to connect to nats", "err", err)
		panic(err)
	}
	defer brokerClient.Drain()

	js, err := jetstream.New(brokerClient)
	if err != nil {
		logger.Error("failed to open nats jetstream", "err", err)
		panic(err)
	}

	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()

	setupCtx, cancel := context.WithTimeout(ctx, 10*time.Second)
	defer cancel()

	parsedStream, err := js.CreateOrUpdateStream(setupCtx, jetstream.StreamConfig{
		Name:     "PARSED",
		Subjects: []string{"snippets.new.>"},
	})
	if err != nil {
		logger.Error("failed to upsert 'parsed' jetstream", "err", err)
		panic(err)
	}

	snippetCons, err := parsedStream.CreateOrUpdateConsumer(setupCtx, jetstream.ConsumerConfig{
		Durable:   "snippet-feed-ingestor",
		AckPolicy: jetstream.AckExplicitPolicy,
	})
	if err != nil {
		logger.Error("failed to upsert 'snippet-ingestor' consumer", "err", err)
		panic(err)
	}

	snippetConsCtx, err := snippetCons.Consume(func(msg jetstream.Msg) {
		var repoRaw RepoRaw
		if err := json.Unmarshal([]byte(msg.Data()), &repoRaw); err != nil {
			logger.Error("skipping snippet")
			return
		}
		logger.Info("consuming new snippet", "id", repoRaw.ID)

		var snippets []Snippet
		if err := json.Unmarshal(repoRaw.Snippets, &snippets); err != nil || len(snippets) == 0 {
			logger.Error("skipping snippet")
			return
		}

		update := SnippetLang{
			SnippetID:      int64(repoRaw.ID),
			ClientLangName: snippets[0].LangClientName,
		}

		err := db.Clauses(clause.OnConflict{
			Columns:   []clause.Column{{Name: "snippet_id"}, {Name: "client_lang_name"}},
			DoNothing: true,
		}).Create(&update).Error
		if err != nil {
			logger.Error("failing lang upsert")
			return
		}

		msg.Ack()
	})
	if err != nil {
		logger.Error("failed to start consuming 'parsed' jetstream", "err", err)
		panic(err)
	}

	defer snippetConsCtx.Stop()

	eventStream, err := js.CreateOrUpdateStream(setupCtx, jetstream.StreamConfig{
		Name:     "EVENTS",
		Subjects: []string{"events.new.>"},
	})
	if err != nil {
		logger.Error("failed to upsert 'events' jetstream", "err", err)
		panic(err)
	}

	_, err = js.CreateOrUpdateStream(setupCtx, jetstream.StreamConfig{
		Name:              "TOTALS",
		Subjects:          []string{"snippets.totals.>"},
		Storage:           jetstream.MemoryStorage,
		MaxMsgsPerSubject: 1,
		Discard:           jetstream.DiscardOld,
	})
	if err != nil {
		logger.Error("failed to upsert 'totals' jetstream", "err", err)
		panic(err)
	}

	eventCons, err := eventStream.CreateOrUpdateConsumer(setupCtx, jetstream.ConsumerConfig{
		Durable:   "event-interactions-ingestor",
		AckPolicy: jetstream.AckExplicitPolicy,
	})
	if err != nil {
		logger.Error("failed to upsert 'event-ingestor' consumer", "err", err)
		panic(err)
	}

	eventConsCtx, err := eventCons.Consume(func(msg jetstream.Msg) {
		var event Event
		if err := json.Unmarshal([]byte(msg.Data()), &event); err != nil {
			logger.Error("skipping event", "err", err)
			return
		}
		logger.Info("consuming new event", "type", event.Type)

		snippetID := event.SnippetID

		if event.Type == "liked" || event.Type == "unliked" {
			var payload SnippetTotalPayload
			shouldPub := false

			err := db.Transaction(func(tx *gorm.DB) error {
				var snippetLang SnippetLang
				if err := tx.Where("snippet_id = ?", snippetID).First(&snippetLang).Error; err != nil {
					logger.Error("couldn't find snippet", "id", snippetID)
					return err
				}

				nudge := 1.0
				var delta int64 = 1

				var dedupChk *gorm.DB

				if event.Type == "liked" {
					dedupChk = tx.Clauses(clause.OnConflict{DoNothing: true}).Create(&Like{
						UserID:    event.UserID,
						SnippetID: snippetID,
					})
				} else {
					nudge *= -1.0
					delta = -1
					dedupChk = tx.Where("user_id = ? AND snippet_id = ?", event.UserID, snippetID).Delete(&Like{})
					if dedupChk.Error != nil {
						// msg.Nak()
						return dedupChk.Error
					}
				}

				if dedupChk.RowsAffected == 0 {
					msg.Ack()
					return nil
				}

				var affinity Affinity
				if err := tx.Where("user_id = ? AND client_lang_name = ?", event.UserID, snippetLang.ClientLangName).First(&affinity).Error; err != nil {
					if errors.Is(err, gorm.ErrRecordNotFound) {
						logger.Info("new affinity record", "user", event.UserID, "lang", snippetLang.ClientLangName)
					} else {
						logger.Error("failed to check affinity record")
						return err
					}
				}

				currDecayed := 0.0
				if err == nil {
					daysPassed := math.Max(0.0, event.ArrivedAt.Sub(affinity.UpdatedAt).Hours()/24.0)
					currDecayed = affinity.Value * math.Exp(-math.Ln2*(daysPassed/14.0))
				}

				newDecayed := math.Max(0.0, math.Min(100.0, currDecayed+nudge))

				err := tx.Clauses(clause.OnConflict{
					Columns: []clause.Column{{Name: "user_id"}, {Name: "client_lang_name"}},
					DoUpdates: clause.Assignments(map[string]interface{}{
						"value":      newDecayed,
						"updated_at": event.ArrivedAt,
					}),
				}).Create(&Affinity{
					UserID:         event.UserID,
					ClientLangName: snippetLang.ClientLangName,
					Value:          newDecayed,
					UpdatedAt:      event.ArrivedAt,
				}).Error
				if err != nil {
					logger.Error("failed to update affinity record")
					// msg.Nak()
					return err
				}

				var totals SnippetTotal
				err = tx.Where("snippet_id = ?", snippetID).First(&totals).Error
				if err != nil && !errors.Is(err, gorm.ErrRecordNotFound) {
					// msg.Nak()
					return err
				}

				trendST, trendLT := 0.0, 0.0
				daysPassed := math.Max(0.0, event.ArrivedAt.Sub(affinity.UpdatedAt).Hours()/24.0)

				trendST = affinity.Value * math.Exp(-math.Ln2*(daysPassed/5.0))
				trendLT = affinity.Value * math.Exp(-math.Ln2*(daysPassed/30.0))

				newLikes := max(0.0, totals.Likes+delta)
				newTrendST := max(0.0, trendST+nudge)
				newTrendLT := max(0.0, trendLT+nudge)

				err = tx.Clauses(clause.OnConflict{
					Columns: []clause.Column{{Name: "id"}},
					DoUpdates: clause.Assignments(map[string]interface{}{
						"likes":                 newLikes,
						"trendiness_long_term":  newTrendLT,
						"trendiness_short_term": newTrendST,
						"updated_at":            event.ArrivedAt,
					}),
				}).Create(&SnippetTotal{
					ID:                  snippetID,
					Likes:               newLikes,
					TrendinessLongTerm:  newTrendLT,
					TrendinessShortTerm: newTrendST,
					UpdatedAt:           event.ArrivedAt,
				}).Error
				if err != nil {
					logger.Error("failed to update totals record")
					// msg.Nak()
					return err
				}

				trendinessLikePrefill := 10.0
				trendiness := (newTrendST * newTrendST) / (newTrendLT + trendinessLikePrefill*trendinessLikePrefill)

				payload = SnippetTotalPayload{
					SnippetID:  snippetID,
					LikeCount:  newLikes,
					Trendiness: trendiness,
					UpdatedAt:  event.ArrivedAt,
				}

				shouldPub = true
				return nil
			})
			if err != nil {
				logger.Error("tx failed")
			}

			if shouldPub {
				payloadBytes, _ := json.Marshal(payload)
				subject := fmt.Sprintf("snippets.%d", snippetID)
				if _, err := js.Publish(context.Background(), subject, payloadBytes); err != nil {
					// msg.Nak()
					return
				}
			}
		}
	})
	if err != nil {
		logger.Error("failed to start consuming 'events' jetstream", "err", err)
		panic(err)
	}

	defer eventConsCtx.Stop()

	base := http.NewServeMux()

	base.HandleFunc("/auth/github/start", handleGitHubStart)
	base.HandleFunc("/auth/github/status", handleGitHubStatus)
	base.HandleFunc("/auth/github/callback", handleGitHubCallback)

	protected := http.NewServeMux()
	protected.HandleFunc("POST /like", handleLike(js))
	// protected.HandleFunc("/tags", handleTags)

	base.Handle("/", authMiddleware(protected))

	if err := http.ListenAndServe(":61746", corsMiddleware(base)); err != nil {
		log.Fatal(err)
	}
}
