# Goravel web app — LDS dev stage (air hot reload) and a static production stage.
FROM lds/go-dev:1.27 AS dev
WORKDIR /app
COPY go.mod go.sum ./
RUN go mod download
COPY . .
ENV APP_HOST=0.0.0.0
EXPOSE 3000
CMD ["air","-c",".air.toml"]

# Production/static build (also the default `docker build .` target).
FROM golang:alpine AS builder

ENV GO111MODULE=on \
    CGO_ENABLED=0

WORKDIR /build
COPY . .
RUN if [ ! -f .env ]; then cp .env.example .env; fi
RUN go run . artisan key:generate
RUN go mod tidy
RUN go build --ldflags "-s -w -extldflags -static" -o main .

FROM alpine:latest

ENV APP_HOST=0.0.0.0

WORKDIR /www

COPY --from=builder /build/main /www/
COPY --from=builder /build/.env /www/.env
COPY --from=builder /build/public/ /www/public/
COPY --from=builder /build/resources/ /www/resources/

ENTRYPOINT ["/www/main"]
