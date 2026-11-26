# CricPulse API

The API uses Loco 1.3, SeaORM 2, and SQLite. From this directory, start it with:

```powershell
cargo loco start
```

Development uses `backend_cricpulse.sqlite`; the app runs migrations on startup. The prior database is retained as `backend_development.sqlite`, with a point-in-time backup at `backend_development.pre-simplification.sqlite`.

The API listens at `http://localhost:5150`. Swagger UI is available at `/swagger-ui`, and the OpenAPI document is at `/api-docs/openapi.json`.

Run checks with `cargo fmt --all`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
