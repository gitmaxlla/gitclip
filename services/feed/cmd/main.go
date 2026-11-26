package main

import (
	"context"
	"encoding/json"
	"fmt"
	"math/rand/v2"
	"net/http"
	"strconv"
	"time"

	"github.com/redis/go-redis/v9"
	"gorm.io/datatypes"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

type Repo struct {
	ID              int64     `json:"id" gorm:"primaryKey;autoIncrement;column:id"`
	FullName        string    `json:"full_name" gorm:"column:full_name"`
	OwnerAvatarURL  string    `json:"owner_avatar_url" gorm:"column:owner_avatar_url"`
	StargazersCount uint32    `json:"stargazers_count" gorm:"column:stargazers_count"`
	LastParsedAt    time.Time `json:"last_parsed_at" gorm:"column:last_parsed_at"`

	Topics   datatypes.JSON `json:"topics" gorm:"column:topics;type:jsonb"`
	Snippets datatypes.JSON `json:"snippets" gorm:"column:snippets;type:jsonb"`
}

type Response struct {
	Items []Repo `json:"items"`
}

var ctx = context.Background()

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

func handler(db *gorm.DB) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		ctx := r.Context()

		limitStr := r.URL.Query().Get("limit")

		limit := 10
		if l, err := strconv.Atoi(limitStr); err == nil {
			if l > 100 {
				l = 100
			}
			limit = l
		}

		var maxID uint64

		_ = gorm.G[Repo](db).Select("COALESCE(MAX(id), 0)").Scan(ctx, &maxID)

		ids := make([]uint64, limit)
		for i := 0; i < limit; i++ {
			ids[i] = rand.Uint64N(maxID) + 1
		}

		snippets, err := gorm.G[Repo](db).Where("id IN ?", ids).Limit(limit).Find(ctx)
		if err != nil {
			http.Error(w, "DB Error", http.StatusInternalServerError)
			return
		}

		response := Response{
			Items: snippets,
		}

		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(response)
	}
}

func main() {
	db, err := gorm.Open(postgres.Open(
		"postgres://user:password@postgres:5432/feed"), &gorm.Config{})
	if err != nil {
		panic(fmt.Errorf("failed to connect to database: %w", err))
	}

	// db.Migrator().DropTable(&Repo{})
	db.AutoMigrate(&Repo{})

	brokerClient := redis.NewClient(&redis.Options{
		Addr: "valkey:6379",
	})

	go func() {
		for {
			res, err := brokerClient.BRPop(ctx, 0, "parsed").Result()
			if err == nil {
				resJSON := res[1]

				var repo Repo
				json.Unmarshal([]byte(resJSON), &repo)

				fmt.Printf("[%v] Got snippet from <%v>\n", time.Now().UTC().UTC().Format("2006-01-02 15:04:05"), repo.FullName)
				err = gorm.G[Repo](db).Create(ctx, &repo)
				if err != nil {
					println(err.Error())
				}
			}
		}
	}()

	mux := http.NewServeMux()
	mux.HandleFunc("/", handler(db))
	err = http.ListenAndServe(":61733", corsMiddleware(mux))
	if err != nil {
		println(err.Error())
	}
}
