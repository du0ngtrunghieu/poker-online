# Poker Trainer Online (`poker.hieudev.xyz`)

Online multiplayer web edition of [`poker-trainer-macos`](https://github.com/du0ngtrunghieu/poker-trainer-macos) built on a **Rust microservice architecture** (`axum` + `tokio` + SQLite WAL), featuring **1:1 macOS casino UI & smooth spring/parabolic animations**, **automatic smart BotAI filling**, **5-step live GTO AI Coach**, and **AAA game security**.

## Architecture

```text
poker-online/
├── crates/
│   ├── poker-core/          # Pure Rust No-Limit Hold'em engine, bitmask 7-card evaluator,
│   │                        # PotManager (side pots/odd chips), BotAI (6 archetypes),
│   │                        # 5-step AICoach, HandReviewer, PokerAcademy, EquityCalculator
│   └── service-common/      # HS256 JWT auth, constant-time PIN/secret verify, SSRF guard,
│                            # secret redaction, zero-dep --healthcheck
├── services/
│   ├── gateway-service/     # :8080 API Gateway, bidirectional WSS proxy, Brotli/Gzip SPA, CSP
│   ├── auth-service/        # :4001 Argon2id accounts, 1-click Guest JWT, SQLite WAL ledger
│   ├── game-service/        # :4002 Actor-per-room multiplayer engine + auto-fill BotAI
│   └── ai-service/          # :4003 Offloaded Monte Carlo equity, BotAI, Coach, LLM proxy
├── web/                     # React 19 + TypeScript + Tailwind v4 + Framer Motion + WebAudio
└── cloudflare/              # Optional $0/mo Cloudflare Worker + R2 static asset edge offload
```

## Key Features
- **Online Multiplayer + Auto-Fill Smart Bots**: Play with friends in 8/9/10-Max `$5/$10` (`1 BI = $1,000 = 20k VND`) public or PIN-locked rooms (`?room=CODE`). Empty seats are automatically filled by 6 exploitative `BotAI` archetypes (`GTO Shark`, `TAG`, `LAG`, `Calling Station`, `Nit`, `Tricky`) and seamlessly handed over when friends join or reconnect.
- **1:1 macOS Casino UI & Animations**: Exact Dark/Light themes, 3 Table Concepts (`Monte-Carlo Emerald`, `Macau Crimson VIP`, `Monaco Midnight`), 3 Custom Vector/SVG Card Decks (`Royal Velvet`, `Obsidian Gold`, `Classic Pro`), 4-color deck, 3D card flips, parabolic chip-toss arcs, rotating golden actor ring, winner sparkles, synthesized WebAudio PCM sound effects, and 4 languages (`VI`, `EN`, `JA`, `ZH`).
- **AAA Game Security**:
  - **Cryptographic Shuffle + Provably Fair SHA-256 Commit-Reveal** (`ChaCha20Rng` seeded from `OsRng`).
  - **Strict Per-Seat Hole-Card Masking**: Raw WebSocket payloads never include opponents' hole cards before showdown.
  - **Server-Authoritative Action Validation & Chip Conservation**: TDA short all-in non-reopening rules, turn timers, rate limits, `Argon2id` passwords, `HttpOnly; Secure; SameSite=Lax` JWT cookies, CSP headers, and SSRF-hardened optional LLM proxy.
- **Zero-Cost Cloudflare Worker + R2 Offload**: Ready-to-deploy `cloudflare/` edge worker offloads static SPA assets at $0/month while proxying `/api/*` and `/ws/*` to the VPS.

## Quick Local Run
```bash
# Run all Rust unit, security, and 300-hand chip-conservation tests
cargo test --workspace

# Build web frontend
npm --prefix web ci && npm --prefix web run build

# Run all 4 microservices locally with Docker Compose
docker compose up --build
# Open http://127.0.0.1:18080
```
