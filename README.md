# Real-Time Chat Application

A working chat application: a Rust/Actix Web backend with JWT authentication and
WebSocket broadcast chat, plus a Rust console client.

## Backend (`backend/`)

- **Framework**: Actix Web
- **Database**: SQLite via Diesel (file-based, no external DB service required)
- **Auth**: Registration and login with bcrypt-hashed passwords and JWT tokens
- **Chat**: WebSocket endpoint gated by a valid JWT, broadcasting messages to all
  connected clients

### Run it

```bash
cd backend
cargo run
```

The server starts on `http://127.0.0.1:8080` and creates `chat.db` (SQLite) automatically
on first run — no manual migration step needed.

Before running, copy `backend/.env.example` to `backend/.env` and set `JWT_SECRET` to a
long random value (`backend/.env` is gitignored, so your real secret never gets
committed). Without it, the server falls back to an insecure default and prints a
warning.

### Endpoints

- `POST /register` — `{"username": "...", "password": "..."}` → `201` with the created
  user (no password hash included), or `500` on failure (e.g. duplicate username).
- `POST /login` — `{"username": "...", "password": "..."}` → `200` with a JWT string on
  success, `401` on invalid credentials.
- `GET /ws?token=<jwt>` — WebSocket upgrade. Requires a valid JWT from `/login`. Any text
  message sent is broadcast to all connected clients as
  `{"username": "<sender>", "message": "<text>"}`.

## Frontend (`frontend/`)

A console chat client (the original design used `termion`, which is Unix-only and cannot
build on Windows — replaced with a portable async console client).

### Run it

```bash
cd frontend
cargo run
```

It prompts for a username/password, lets you register or log in, then connects to the
backend's WebSocket and drops you into a live chat loop — type a line and press Enter to
send; incoming messages from other clients print as `username: message`.

## Notes / known limitations

- No chat history/persistence — messages are broadcast live only, not stored.
- No password reset or profile management endpoints.
- No rate limiting on `/register` or `/login`.
