# CricPulse

CricPulse manages cricket players and performance records, then ranks batsmen by total runs and bowlers by total wickets. Rankings are deterministic and rule based.

## Start locally

Requirements: Rust and Cargo, Node.js, and npm.

Start the API from `backend`:

```powershell
cargo loco start
```

Start the frontend from `frontend` in a second terminal:

```powershell
npm install
npm run dev
```

Open the Vite URL printed by the frontend (normally `http://localhost:5173`). The API listens at `http://localhost:5150`, and Swagger UI is at `http://localhost:5150/swagger-ui`.

The app uses SQLite at `backend/backend_cricpulse.sqlite`. The prior development database remains at `backend/backend_development.sqlite`; a pre-simplification copy is also kept at `backend/backend_development.pre-simplification.sqlite`.

## API

Players support `GET` and `POST /api/players`, and `GET`, `PUT`, and `DELETE /api/players/{id}`. The list is paginated and returns `items` with pagination metadata.

Performances support `GET` and `POST /api/performances`, and `GET`, `PUT`, and `DELETE /api/performances/{id}`. The list returns an array. Players accept `name` and `role`; performances accept `player_id`, `runs`, and `wickets`.

Deleting a player also deletes their performance records. The accepted roles for new or updated players are `Batsman` and `Bowler`.

## Checks

From `backend`, run `cargo fmt --all`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`. From `frontend`, run `npm run lint` and `npm run build`.
