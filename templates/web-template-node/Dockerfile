# =============================================================================
# Node.js web app — live reload via tsx watch, from the shared base lds/node-dev.
# =============================================================================
FROM lds/node-dev:26.3 AS dev
WORKDIR /app
COPY package*.json ./
RUN npm install
COPY . .
EXPOSE 3000
CMD ["npm", "run", "dev"]
