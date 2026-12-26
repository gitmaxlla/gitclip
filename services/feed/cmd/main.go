package main

import (
	"context"
	"encoding/json"
	"fmt"
	"log/slog"
	"math/rand/v2"
	"net/http"
	"os"
	"os/signal"
	"strconv"
	"strings"
	"syscall"
	"time"

	"github.com/golang-jwt/jwt/v5"
	"github.com/nats-io/nats.go"
	"github.com/nats-io/nats.go/jetstream"
	"gorm.io/datatypes"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

type RepoRaw struct {
	ID              int64     `json:"id" gorm:"primaryKey;autoIncrement;column:id"`
	FullName        string    `json:"full_name" gorm:"column:full_name"`
	OwnerAvatarURL  string    `json:"owner_avatar_url" gorm:"column:owner_avatar_url"`
	StargazersCount uint32    `json:"stargazers_count" gorm:"column:stargazers_count"`
	LastParsedAt    time.Time `json:"last_parsed_at" gorm:"column:last_parsed_at"`

	Topics   datatypes.JSON `json:"topics" gorm:"column:topics;type:jsonb"`
	Snippets datatypes.JSON `json:"snippets" gorm:"column:snippets;type:jsonb"`
}

type SnippetTotalPayload struct {
	SnippetID  int64     `json:"snippet_id"`
	LikeCount  int64     `json:"like_count"`
	Trendiness float64   `json:"trendiness"`
	UpdatedAt  time.Time `json:"updated_at"`
}

type Repo struct {
	RepoRaw    `gorm:"embedded"`
	Likes      int     `json:"likes" gorm:"column:likes;index"`
	Trendiness float64 `json:"trendiness" gorm:"column:trendiness;index"`
	Slice      float64 `json:"slice" gorm:"column:slice;index"`
}

type Response struct {
	Items []Repo `json:"items"`
}

var ctx = context.Background()

type ctxKey string

const userKey ctxKey = "user"

var jwtSecret = []byte(os.Getenv("JWT_REFRESH_SECRET"))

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

func authMiddleware(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		bearerPfx := "Bearer "
		h := r.Header.Get("Authorization")
		if strings.HasPrefix(h, bearerPfx) {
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
			return
		}

		next.ServeHTTP(w, r)
	})
}

func userFrom(r *http.Request) (string, bool) {
	c, ok := r.Context().Value(userKey).(jwt.MapClaims)
	id, ok := c["sub"].(string)
	return id, ok
}

func handler(db *gorm.DB) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		limitStr := r.URL.Query().Get("limit")

		limit := 10
		if l, err := strconv.Atoi(limitStr); err == nil {
			if l > 100 {
				l = 100
			}
			limit = l
		}

		// userID, ok := userFrom(r)

		sliceAt := rand.Float32()
		snippets := make([]Repo, 0)

		if err := db.Where("slice >= ?", sliceAt).
			Order("slice ASC").Limit(limit).Find(&snippets).Error; err != nil {
			http.Error(w, "DB Error", http.StatusInternalServerError)
			return
		}

		if len(snippets) < limit {
			var roundAboutSnippets []Repo
			remaining := limit - len(snippets)

			if err := db.Where("slice < ?", sliceAt).
				Order("slice ASC").Limit(remaining).Find(&roundAboutSnippets).Error; err != nil {
				http.Error(w, "DB Error", http.StatusInternalServerError)
				return
			}

			snippets = append(snippets, roundAboutSnippets...)
		}

		response := Response{
			Items: snippets,
		}

		writeJSON(w, http.StatusOK, response)
	}
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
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
	db.AutoMigrate(&Repo{})

	// brokerClient := redis.NewClient(&redis.Options{
	// 	Addr: "valkey:6379",
	// })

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

	totalStream, err := js.CreateOrUpdateStream(setupCtx, jetstream.StreamConfig{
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

	snippetCons, err := parsedStream.CreateOrUpdateConsumer(setupCtx, jetstream.ConsumerConfig{
		Durable:   "snippet-feed-ingestor",
		AckPolicy: jetstream.AckExplicitPolicy,
	})
	if err != nil {
		logger.Error("failed to upsert 'snippet-ingestor' consumer", "err", err)
		panic(err)
	}

	totalsCons, err := totalStream.CreateOrUpdateConsumer(setupCtx, jetstream.ConsumerConfig{
		Durable:   "totals-feed-ingestor",
		AckPolicy: jetstream.AckExplicitPolicy,
	})
	if err != nil {
		logger.Error("failed to upsert 'event-ingestor' consumer", "err", err)
		panic(err)
	}

	snippetConsCtx, err := snippetCons.Consume(func(msg jetstream.Msg) {
		var repoRaw RepoRaw
		json.Unmarshal([]byte(msg.Data()), &repoRaw)
		logger.Info("consuming new snippet", "msg", string(msg.Data()))

		repo := Repo{
			RepoRaw: repoRaw,
			Likes:   0,
			Slice:   rand.Float64(),
		}
		err = gorm.G[Repo](db).Create(ctx, &repo)
		if err != nil {
			println(err.Error())
		} else {
			msg.Ack()
		}
	})
	if err != nil {
		logger.Error("failed to start consuming 'parsed' jetstream", "err", err)
		panic(err)
	}

	defer snippetConsCtx.Stop()

	totalsConsCtx, err := totalsCons.Consume(func(msg jetstream.Msg) {
		var totals SnippetTotalPayload
		if err := json.Unmarshal([]byte(msg.Data()), &totals); err != nil {
			logger.Error("skipping totals")
			return
		}
		logger.Info("consuming new totals", "id", totals.SnippetID)

		err := db.Model(&Repo{}).
			Where("id = ? AND (updated_at IS NULL OR updated_at <= ?)", totals.SnippetID, totals.UpdatedAt).
			Updates(map[string]interface{}{
				"likes":      totals.LikeCount,
				"trendiness": totals.Trendiness,
				"updated_at": totals.UpdatedAt,
			}).Error
		if err != nil {
			logger.Error("failed to update repo totals", "id", totals.SnippetID, "err", err)
			// msg.Nak()
			return
		}
	})
	if err != nil {
		logger.Error("failed to start consuming 'totals' jetstream", "err", err)
		panic(err)
	}

	defer totalsConsCtx.Stop()

	// go func() {
	// 	for {
	// 		res, err := brokerClient.BRPop(ctx, 0, "parsed").Result()
	// 		if err == nil {
	// 			resJSON := res[1]
	//
	// 			var repo Repo
	// 			json.Unmarshal([]byte(resJSON), &repo)
	//
	// 			fmt.Printf("[%v] Got snippet from <%v>\n", time.Now().UTC().UTC().Format("2006-01-02 15:04:05"), repo.FullName)
	// 			err = gorm.G[Repo](db).Create(ctx, &repo)
	// 			if err != nil {
	// 				println(err.Error())
	// 			}
	// 		}
	// 	}
	// }()

	mux := http.NewServeMux()
	mux.Handle("/", authMiddleware(handler(db)))
	err = http.ListenAndServe(":61733", corsMiddleware(mux))
	if err != nil {
		println(err.Error())
	}

	<-ctx.Done()
}
