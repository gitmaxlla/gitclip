FROM golang:alpine3.24 AS base
WORKDIR /app
COPY go.mod go.sum ./
RUN --mount=type=cache,target=/go/pkg/mod \
  go mod download

FROM base AS builder
WORKDIR /app
COPY . .
RUN CGO_ENABLED=0 GOOS=linux go build -ldflags="-s -w" -o /app/server /app/cmd

FROM gcr.io/distroless/static-debian12:nonroot AS prod
COPY --from=builder /app/server /server
ENTRYPOINT [ "/server" ]

FROM base AS dev
RUN go install github.com/air-verse/air@v1.67.4
CMD ["air", "-c", ".air.toml"]
