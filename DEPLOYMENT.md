# CricPulse deployment

This repository contains a Vite frontend in `frontend/` and a Loco 1.3 Rust
backend in `backend/`. The backend is built with SeaORM's PostgreSQL driver;
`render.yaml` defines a Render Rust web service and PostgreSQL database. The
frontend is configured by `frontend/vercel.json` for Vite output in `dist/`.

## Current deployment state

These files prepare the project for deployment, but no Render or Vercel account
is connected in this workspace, so no hosted service or live deployment has
been created or verified. The current HTTP controllers are Players and
Performances. Teams and Matches have database migrations but do not currently
have REST controllers. Swagger UI and the OpenAPI JSON are served by the
backend.

The historical migration `m20261124_100000_simplify_players_and_performances`
drops legacy tables. It now checks all legacy tables first and aborts before
any schema changes if it finds a row. Do not remove that guard or run an
unreviewed destructive migration against a database with records. The SQLite
data files in a developer's working copy are ignored by Git and are not copied
to Render; this deployment configuration creates a new PostgreSQL database.
Existing local SQLite data therefore needs a separately reviewed, explicit
export/import plan before production cutover.

## Render

1. Connect the existing CricPulse GitHub repository in Render and create a
   Blueprint from `render.yaml` on the intended branch. The service name fixes
   the backend URL as `https://cricpulse-api.onrender.com`.
2. When Render prompts for the unsynced `FRONTEND_ORIGIN`, set it to the exact
   deployed Vercel origin, for example `https://your-project.vercel.app` (no
   path and no trailing slash). The backend production CORS allowlist uses this
   value.
3. Review the plan and database lifecycle in Render before provisioning. The
   Blueprint selects free plans to avoid creating billable resources
   automatically. Render's free PostgreSQL databases expire after 30 days and
   do not include backups; this is suitable only for a disposable demo, not a
   durable production database. Upgrade and backup decisions should be made in
   the Render account before relying on stored data.
4. Render supplies `PORT`; Loco reads it from production config and binds to
   `0.0.0.0`. The service starts with the verified command:

   ```sh
   ./target/release/backend-cli -e production start
   ```

   Render's paid web services support a pre-deploy migration command, but the
   free service plan does not. This Blueprint uses Loco's configured
   `DB_AUTO_MIGRATE=true`, which applies pending migrations during startup
   before the server begins accepting requests. Keep this service at one
   instance while using startup migrations. Do not deploy against a populated
   database until the guarded simplification migration has a reviewed data
   preservation plan.
5. Render checks `/_health`. Swagger UI is at
   `https://cricpulse-api.onrender.com/swagger-ui` and the OpenAPI document is
   at `https://cricpulse-api.onrender.com/api-docs/openapi.json`.

## Vercel

Create a Vercel project from the same repository and set its **Root Directory**
to `frontend`. Vercel reads `frontend/vercel.json`; the effective build command
is `npm run build` and the output directory is `dist`.

Set this project environment variable for Production (and Preview if previews
should call the production backend):

| Variable | Value |
| --- | --- |
| `VITE_API_URL` | `https://cricpulse-api.onrender.com/api` |

Redeploy after setting it. Copy the resulting production frontend origin into
Render's `FRONTEND_ORIGIN` and redeploy the backend. No SPA fallback rewrite is
needed by the current frontend, which does not use a client-side router.

## Environment variables

| Variable | Platform | Required | Source/purpose |
| --- | --- | --- | --- |
| `DATABASE_URL` | Render | Yes | Render Blueprint connection string for `cricpulse-db`; consumed by Loco/SeaORM. |
| `HOST` | Render | Yes | Public backend origin; the Blueprint sets `https://cricpulse-api.onrender.com`. |
| `FRONTEND_ORIGIN` | Render | Yes | Exact Vercel production origin; entered as an unsynced Blueprint variable and used for CORS. |
| `BINDING` | Render | No | Set to `0.0.0.0` by the Blueprint. |
| `PORT` | Render | No | Supplied by Render and read by Loco. |
| `DB_AUTO_MIGRATE` | Render | No | Set to `true` by the Blueprint for one-instance startup migration. |
| `LOG_LEVEL` | Render | No | Defaults to `info` in production config. |
| `VITE_API_URL` | Vercel | Yes | Backend API base URL, including `/api`. |

Do not put database credentials or other secrets in this file or in Git.

## Existing API routes

Swagger's generated OpenAPI document is the source of truth for request and
response schemas. The currently registered CRUD routes are:

| Resource | Routes |
| --- | --- |
| Players | `GET /api/players`, `GET /api/players/{id}`, `POST /api/players`, `PUT /api/players/{id}`, `DELETE /api/players/{id}` |
| Performances | `GET /api/performances`, `GET /api/performances/{id}`, `POST /api/performances`, `PUT /api/performances/{id}`, `DELETE /api/performances/{id}` |

There are currently no Teams or Matches HTTP endpoints to document or deploy.

## Local verification and redeployment

From `backend/`, use the existing Loco CLI:

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo run --bin backend-cli -- routes
```

From `frontend/`:

```sh
npm ci
npm run lint
npm run build
```

After connecting the repository, each pushed commit to the configured branch
triggers the Render and Vercel builds. Verify the Render health check, API
responses, Swagger UI, and browser network requests after each production
deployment. Local builds do not verify hosted account configuration,
PostgreSQL connectivity, or live frontend-to-backend CORS.
