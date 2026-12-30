# Server-Assistant — Self-Hosted AI Platform

[![CI](https://github.com/limiticel/Server-Assistant/actions/workflows/ci.yml/badge.svg)](https://github.com/limiticel/Server-Assistant/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![Axum](https://img.shields.io/badge/Axum-8A2BE2)
![Vue 3](https://img.shields.io/badge/Vue%203-42b883?logo=vuedotjs&logoColor=white)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-4169E1?logo=postgresql&logoColor=white)

A self-hosted, **ChatGPT-style AI platform** with a **Rust/Axum** backend and a **Vue 3** frontend. It exposes an **OpenAI-compatible** gateway, streams responses over **Server-Sent Events**, and runs **dynamic function-calling tools** (HTTP, SSH, infrastructure) that you create from an admin panel — no redeploy required.

## Screenshots

> Placeholders below — swap them for real captures (see [`docs/screenshots/`](docs/screenshots/)).

| Chat (token streaming) | Dynamic tool builder |
|---|---|
| ![Chat screen](docs/screenshots/chat.svg) | ![Tool builder](docs/screenshots/mcp-tools.svg) |

![Admin dashboard](docs/screenshots/dashboard.svg)

## Why it's interesting

- **Bring your own model** — OpenAI-compatible gateway, so any compatible provider plugs in and existing OpenAI client libraries work unchanged.
- **Dynamic tools (MCP-style)** — define tools in `/admin/mcp-tools`; they're stored in PostgreSQL and executed by the backend when the model calls them, with no redeploy.
- **Real function calling** — tool schemas are sent to the provider; when the model picks a tool, the backend runs it locally and feeds the result back into the conversation.
- **Streaming** — token-by-token responses via SSE.

## Architecture

```mermaid
flowchart LR
    U["User / Browser"] -->|HTTPS| FE["Vue 3 SPA — chat + admin"]
    EXT["External apps / scripts"] -->|"/v1 OpenAI-compatible"| API
    FE -->|"REST + SSE"| API["Axum API layer"]

    subgraph BE["Rust backend (layered)"]
      API --> APP["Application — use cases"]
      APP --> DOM["Domain — models & rules"]
      APP --> INFRA["Infrastructure"]
    end

    INFRA -->|SQLx| PG[("PostgreSQL")]
    INFRA -->|"OpenAI-compatible API"| LLM["AI provider / model"]
    INFRA -->|"HTTP / SSH"| TOOLS["Local tool executor"]
```

Layered, framework-independent Rust backend:

```
backend/src/
  api/             HTTP routes & handlers (Axum)
  application/     use cases
  domain/          core models & rules
  infrastructure/  persistence, AI providers, local tool executor
  auth/            JWT authentication
  telemetry/       structured tracing
  shared/ config/  cross-cutting concerns & configuration
```

- **Backend:** Rust · Axum · SQLx (PostgreSQL) · JWT · SSE · tracing
- **Frontend:** Vue 3 · Vite · TypeScript · Pinia · Tailwind CSS
- **Deploy:** Docker Compose · Nginx · systemd

## How function calling works

```mermaid
sequenceDiagram
    participant U as User
    participant API as Axum API
    participant DB as PostgreSQL
    participant P as AI provider
    participant T as Tool executor

    U->>API: POST /api/chat/:id/messages
    API->>DB: load conversation + tool schemas
    API->>P: prompt + available tools
    P-->>API: "call tool X(args)"
    API->>T: execute X (HTTP / SSH / text)
    T-->>API: result
    API->>P: tool result
    P-->>API: final answer (streamed)
    API-->>U: tokens over SSE
```

## Design decisions & trade-offs

- **Layered / framework-independent core.** `domain` and `application` don't depend on Axum or SQLx, so business rules are unit-testable and the web/DB layers are swappable. Trade-off: more explicit wiring (ports/adapters) in exchange for low coupling.
- **OpenAI-compatible gateway (`/v1`).** Any OpenAI-compatible provider plugs in and standard OpenAI client libraries work as-is — no vendor lock-in. Trade-off: the API surface is constrained to that shape.
- **Database-driven dynamic tools.** Tools are defined in the admin panel and stored in PostgreSQL, so capabilities change without a redeploy. Each tool carries its own scope/credentials and every execution is logged. Trade-off: running config-defined actions demands strict validation — tools are **typed** (`api` / `ssh` / `infra` / `text`) with **templated** inputs, never free-form shell.
- **Streaming over SSE (not WebSockets).** Replies are a one-directional server→client token stream; SSE is simpler, runs over plain HTTP, and reconnects automatically. Trade-off: no client→server streaming (not needed here).
- **Stateless JWT auth with roles.** Admin-only routes gate tool and provider management. Covered by unit tests (token round-trip, tampering rejected) that run in CI.

## Tool types (local executor)

| `kind` | What it does |
|---|---|
| `api` / `http` | Calls an HTTP(S) API — `method`, `url`, `headers`, `query`, `body`, `timeout_seconds` |
| `ssh` / `infra_ssh` | Runs non-interactive SSH commands on an authorized server |
| `infra` | Infrastructure actions (`runtime: "local"` or `"ssh"`) |
| `abstract` / `static` / `text` | Returns templated text with `{{param}}` interpolation |

Templates support `{{param_name}}` in `url`, `headers`, `query`, `body` and static responses.

## Quick start

```bash
cp .env.example .env
docker compose up -d postgres redis
cd backend && cargo run
# in another terminal
cd frontend && npm install && npm run dev
```

## Main routes

- `POST /api/auth/register` · `POST /api/auth/login`
- `GET /api/conversations` · `POST /api/conversations`
- `POST /api/chat/:conversation_id/messages` — streams the reply over SSE
- `GET` / `POST /api/admin/mcp-tools` — manage dynamic tools
- `POST /v1/chat/completions` — OpenAI-compatible gateway

## Tests

```bash
cd backend && cargo test
```

Unit tests cover JWT issue/verify (and rejection of tampered tokens) and the tool-template interpolation engine; they run on every push via GitHub Actions.

## What this project demonstrates

Backend engineering in Rust with a clean, layered architecture: JWT authentication, streaming APIs, third-party AI-provider integration, and a safe, database-driven dynamic tool-execution system — the kind of infrastructure that sits behind modern AI products.
