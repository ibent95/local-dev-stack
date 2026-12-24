# =============================================================================
# Go web app — live reload via air, from the shared base lds/go-dev.
# =============================================================================
FROM lds/go-dev:1.26 AS dev
WORKDIR /app
COPY go.mod go.sum ./
RUN go mod download || true
COPY . .
EXPOSE 8080
CMD ["air", "-c", ".air.toml"]
