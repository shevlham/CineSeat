# Image "web": frontend hasil build + nginx sebagai load balancer untuk /api.
# Build dari folder root repo:  docker build -f frontend/Dockerfile -t cineseat/web .

# ---- tahap build ----
FROM node:22-alpine AS build
WORKDIR /app
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY frontend/ ./
RUN npm run build

# ---- tahap runtime ----
FROM nginx:1.27-alpine
COPY deploy/nginx/nginx.conf /etc/nginx/nginx.conf
COPY --from=build /app/dist /usr/share/nginx/html
EXPOSE 80
