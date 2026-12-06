# ---- tahap build ----
FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY seed ./seed
COPY tests ./tests
RUN cargo build --release --locked --bin cineseat-api --bin seed

# ---- tahap runtime ----
# Distroless: hanya glibc + sertifikat CA, tanpa shell/package manager, berjalan sebagai non-root.
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /app/target/release/cineseat-api /usr/local/bin/cineseat-api
COPY --from=build /app/target/release/seed /usr/local/bin/seed
EXPOSE 8080
USER nonroot
CMD ["cineseat-api"]
