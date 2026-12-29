# Server-Assistant — Self-Hosted AI Platform

[![CI](https://github.com/limiticel/Server-Assistant/actions/workflows/ci.yml/badge.svg)](https://github.com/limiticel/Server-Assistant/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![Axum](https://img.shields.io/badge/Axum-8A2BE2)
![Vue 3](https://img.shields.io/badge/Vue%203-42b883?logo=vuedotjs&logoColor=white)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-4169E1?logo=postgresql&logoColor=white)

A self-hosted, **ChatGPT-style AI platform** with a **Rust/Axum** backend and a **Vue 3** frontend. It exposes an **OpenAI-compatible** gateway, streams responses over **Server-Sent Events**, and runs **dynamic function-calling tools** (HTTP, SSH, infrastructure) that you create from an admin panel — no redeploy required.

## Why it's interesting

- **Bring your own model** — OpenAI-compatible gateway, so any compatible provider plugs in.
- **Dynamic tools (MCP-style)** — define tools in `/admin/mcp-tools`; they're stored in PostgreSQL and executed by the backend when the model calls them.
- **Real function calling** — tool schemas are sent to the provider; when the model picks a tool, the backend runs it locally and feeds the result back into the conversation.
- **Streaming** — token-by-token responses via SSE.

## Architecture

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

## What this project demonstrates

Backend engineering in Rust with a clean, layered architecture: JWT authentication, streaming APIs, third-party AI-provider integration, and a safe, database-driven dynamic tool-execution system — the kind of infrastructure that sits behind modern AI products.
