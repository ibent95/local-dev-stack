# =============================================================================
# React SPA (Vite) — Node dev container with HMR.
# =============================================================================
FROM lds/node-dev:26.3 AS dev
WORKDIR /app
EXPOSE 5173
CMD ["sh", "-c", "npm install && npm run dev -- --host 0.0.0.0 --port 5173"]
