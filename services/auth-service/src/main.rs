use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use parking_lot::Mutex;
use poker_core::{
    BankrollPoint, DecisionGrade, GameConfig, HandRecord, PlayerWinrateRecord, SessionStats,
};
use rand::rngs::OsRng;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use service_common::{
    extract_claims, init_tracing, issue_jwt, maybe_run_healthcheck, sanitize_display_name,
    verify_internal_secret, RuntimeSecrets, SESSION_COOKIE_NAME,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tower_http::limit::RequestBodyLimitLayer;
use uuid::Uuid;

struct AppState {
    db: Mutex<Connection>,
    secrets: RuntimeSecrets,
    login_failures: Mutex<HashMap<String, (u32, Instant)>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AuthResponse {
    user: UserProfileDto,
    token: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct UserProfileDto {
    id: String,
    username: String,
    display_name: String,
    is_guest: bool,
    config: GameConfig,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GuestRequest {
    display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegisterRequest {
    username: String,
    password: String,
    display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CompleteLessonReq {
    lesson_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecordHandInternalReq {
    user_id: String,
    record: HandRecord,
    winrate_deltas: Vec<WinrateDeltaDto>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WinrateDeltaDto {
    id: String,
    name: String,
    archetype_tag: String,
    is_hero: bool,
    won: bool,
    net_chips: i64,
}

#[tokio::main]
async fn main() {
    if let Some(code) = maybe_run_healthcheck(4001) {
        std::process::exit(code);
    }
    init_tracing("auth-service");
    let secrets = RuntimeSecrets::from_env();
    let db_path = std::env::var("AUTH_DB_PATH").unwrap_or_else(|_| "/data/poker.db".into());
    if let Some(parent) = PathBuf::from(&db_path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let conn = Connection::open(&db_path).expect("Failed to open SQLite DB");
    init_schema(&conn).expect("Failed to initialize SQLite schema");

    let state = Arc::new(AppState {
        db: Mutex::new(conn),
        secrets,
        login_failures: Mutex::new(HashMap::new()),
    });

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/api/auth/guest", post(guest_session))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/me", get(get_me))
        .route("/api/auth/config", post(update_config))
        .route("/api/stats/me", get(get_stats))
        .route("/api/stats/reset", post(reset_stats))
        .route("/api/stats/lesson-complete", post(complete_lesson))
        .route("/api/hands", get(get_hands))
        .route("/internal/ledger/record-hand", post(record_hand_internal))
        .layer(RequestBodyLimitLayer::new(512 * 1024))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4001);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("bind auth-service");
    tracing::info!(port, db = %db_path, "auth-service listening");
    axum::serve(listener, app).await.expect("serve auth-service");
}

fn init_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            username TEXT UNIQUE NOT NULL,
            display_name TEXT NOT NULL,
            password_hash TEXT,
            is_guest INTEGER NOT NULL DEFAULT 1,
            config_json TEXT NOT NULL,
            stats_json TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS hand_records (
            id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            hand_number INTEGER NOT NULL,
            record_json TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_hand_records_user ON hand_records(user_id, created_at DESC);
        ",
    )
}

async fn healthz() -> &'static str {
    "ok"
}

fn session_cookie_header(token: &str, is_prod: bool) -> HeaderValue {
    let secure = if is_prod { "; Secure" } else { "" };
    let val = format!(
        "{SESSION_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=1209600{secure}"
    );
    HeaderValue::from_str(&val).unwrap()
}

fn clear_cookie_header(is_prod: bool) -> HeaderValue {
    let secure = if is_prod { "; Secure" } else { "" };
    let val = format!("{SESSION_COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure}");
    HeaderValue::from_str(&val).unwrap()
}

fn build_auth_response(user: UserProfileDto, token: String, is_prod: bool) -> Response {
    let mut res = (StatusCode::OK, Json(AuthResponse { user, token: token.clone() })).into_response();
    res.headers_mut()
        .insert(SET_COOKIE, session_cookie_header(&token, is_prod));
    res
}

async fn guest_session(
    State(state): State<Arc<AppState>>,
    Json(req): Json<GuestRequest>,
) -> Response {
    let id = Uuid::new_v4().to_string();
    let short = &id[..6];
    let username = format!("guest_{short}");
    let fallback = format!("Bạn ({short})");
    let display_name = req
        .display_name
        .as_deref()
        .map(|s| sanitize_display_name(s, &fallback))
        .unwrap_or(fallback);
    let config = GameConfig::default();
    let stats = SessionStats::default();
    let config_json = serde_json::to_string(&config).unwrap();
    let stats_json = serde_json::to_string(&stats).unwrap();

    {
        let db = state.db.lock();
        if let Err(e) = db.execute(
            "INSERT INTO users (id, username, display_name, password_hash, is_guest, config_json, stats_json, created_at)
             VALUES (?1, ?2, ?3, NULL, 1, ?4, ?5, ?6)",
            params![id, username, display_name, config_json, stats_json, Utc::now().to_rfc3339()],
        ) {
            tracing::error!(error = %e, "guest insert failed");
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": "Không tạo được phiên khách"}))).into_response();
        }
    }

    let token = issue_jwt(&id, &username, &display_name, true, &state.secrets.jwt_secret).unwrap();
    build_auth_response(
        UserProfileDto {
            id,
            username,
            display_name,
            is_guest: true,
            config,
        },
        token,
        state.secrets.is_production,
    )
}

async fn register(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterRequest>,
) -> Response {
    let username = req.username.trim().to_lowercase();
    if username.len() < 3
        || username.len() > 24
        || !username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Tên đăng nhập 3–24 ký tự (chữ, số, _, -)"})),
        )
            .into_response();
    }
    if req.password.len() < 8 || req.password.len() > 128 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Mật khẩu cần tối thiểu 8 ký tự"})),
        )
            .into_response();
    }
    let display_name = req
        .display_name
        .as_deref()
        .map(|s| sanitize_display_name(s, &username))
        .unwrap_or_else(|| username.clone());

    let salt = SaltString::generate(&mut OsRng);
    let Ok(hash) = Argon2::default().hash_password(req.password.as_bytes(), &salt) else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "Lỗi mã hóa mật khẩu"})),
        )
            .into_response();
    };
    let hash_str = hash.to_string();
    let id = Uuid::new_v4().to_string();
    let config = GameConfig::default();
    let stats = SessionStats::default();
    let config_json = serde_json::to_string(&config).unwrap();
    let stats_json = serde_json::to_string(&stats).unwrap();

    {
        let db = state.db.lock();
        let res = db.execute(
            "INSERT INTO users (id, username, display_name, password_hash, is_guest, config_json, stats_json, created_at)
             VALUES (?1, ?2, ?3, ?4, 0, ?5, ?6, ?7)",
            params![id, username, display_name, hash_str, config_json, stats_json, Utc::now().to_rfc3339()],
        );
        if res.is_err() {
            return (
                StatusCode::CONFLICT,
                Json(serde_json::json!({"error": "Tên đăng nhập đã tồn tại"})),
            )
                .into_response();
        }
    }

    let token = issue_jwt(&id, &username, &display_name, false, &state.secrets.jwt_secret).unwrap();
    build_auth_response(
        UserProfileDto {
            id,
            username,
            display_name,
            is_guest: false,
            config,
        },
        token,
        state.secrets.is_production,
    )
}

async fn login(State(state): State<Arc<AppState>>, Json(req): Json<LoginRequest>) -> Response {
    let username = req.username.trim().to_lowercase();
    {
        let mut fails = state.login_failures.lock();
        if let Some((count, since)) = fails.get(&username) {
            if *count >= 5 && since.elapsed() < Duration::from_secs(120) {
                return (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(serde_json::json!({"error": "Thử đăng nhập quá nhiều lần, vui lòng đợi 2 phút"})),
                )
                    .into_response();
            }
            if since.elapsed() >= Duration::from_secs(120) {
                fails.remove(&username);
            }
        }
    }

    let row: Option<(String, String, String, Option<String>, i64, String)> = {
        let db = state.db.lock();
        db.query_row(
            "SELECT id, username, display_name, password_hash, is_guest, config_json FROM users WHERE username = ?1",
            params![username],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )
        .ok()
    };

    let Some((id, uname, display_name, Some(hash_str), is_guest_int, config_json)) = row else {
        record_login_failure(&state, &username);
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "Sai tên đăng nhập hoặc mật khẩu"})),
        )
            .into_response();
    };

    let ok = PasswordHash::new(&hash_str)
        .ok()
        .map(|ph| Argon2::default().verify_password(req.password.as_bytes(), &ph).is_ok())
        .unwrap_or(false);
    if !ok {
        record_login_failure(&state, &username);
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "Sai tên đăng nhập hoặc mật khẩu"})),
        )
            .into_response();
    }
    state.login_failures.lock().remove(&username);

    let config: GameConfig = serde_json::from_str(&config_json).unwrap_or_default();
    let is_guest = is_guest_int != 0;
    let token = issue_jwt(&id, &uname, &display_name, is_guest, &state.secrets.jwt_secret).unwrap();
    build_auth_response(
        UserProfileDto {
            id,
            username: uname,
            display_name,
            is_guest,
            config,
        },
        token,
        state.secrets.is_production,
    )
}

fn record_login_failure(state: &AppState, username: &str) {
    let mut fails = state.login_failures.lock();
    let entry = fails
        .entry(username.to_string())
        .or_insert((0, Instant::now()));
    entry.0 += 1;
    entry.1 = Instant::now();
}

async fn logout(State(state): State<Arc<AppState>>) -> Response {
    let mut res = (StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response();
    res.headers_mut()
        .insert(SET_COOKIE, clear_cookie_header(state.secrets.is_production));
    res
}

async fn get_me(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let Some(claims) = extract_claims(&headers, &state.secrets.jwt_secret) else {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "Chưa đăng nhập"}))).into_response();
    };
    let db = state.db.lock();
    let row: Option<(String, String, i64, String)> = db
        .query_row(
            "SELECT username, display_name, is_guest, config_json FROM users WHERE id = ?1",
            params![claims.sub],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .ok();
    let Some((username, display_name, is_guest_int, config_json)) = row else {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "Phiên không tồn tại"}))).into_response();
    };
    let config: GameConfig = serde_json::from_str(&config_json).unwrap_or_default();
    let token = service_common::extract_token_from_headers(&headers).unwrap_or_default();
    (
        StatusCode::OK,
        Json(AuthResponse {
            user: UserProfileDto {
                id: claims.sub,
                username,
                display_name,
                is_guest: is_guest_int != 0,
                config,
            },
            token,
        }),
    )
        .into_response()
}

async fn update_config(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(config): Json<GameConfig>,
) -> Response {
    let Some(claims) = extract_claims(&headers, &state.secrets.jwt_secret) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let json = serde_json::to_string(&config).unwrap();
    let db = state.db.lock();
    let _ = db.execute(
        "UPDATE users SET config_json = ?1 WHERE id = ?2",
        params![json, claims.sub],
    );
    (StatusCode::OK, Json(config)).into_response()
}

async fn get_stats(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let Some(claims) = extract_claims(&headers, &state.secrets.jwt_secret) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let db = state.db.lock();
    let stats_json: Option<String> = db
        .query_row(
            "SELECT stats_json FROM users WHERE id = ?1",
            params![claims.sub],
            |r| r.get(0),
        )
        .ok();
    let stats: SessionStats = stats_json
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    (StatusCode::OK, Json(stats)).into_response()
}

async fn reset_stats(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let Some(claims) = extract_claims(&headers, &state.secrets.jwt_secret) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let fresh = SessionStats::default();
    let json = serde_json::to_string(&fresh).unwrap();
    let db = state.db.lock();
    let _ = db.execute(
        "UPDATE users SET stats_json = ?1 WHERE id = ?2",
        params![json, claims.sub],
    );
    let _ = db.execute("DELETE FROM hand_records WHERE user_id = ?1", params![claims.sub]);
    (StatusCode::OK, Json(fresh)).into_response()
}

async fn complete_lesson(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<CompleteLessonReq>,
) -> Response {
    let Some(claims) = extract_claims(&headers, &state.secrets.jwt_secret) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let db = state.db.lock();
    let mut stats: SessionStats = db
        .query_row(
            "SELECT stats_json FROM users WHERE id = ?1",
            params![claims.sub],
            |r| r.get::<_, String>(0),
        )
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    if !stats.completed_lesson_ids.contains(&req.lesson_id) {
        stats.completed_lesson_ids.push(req.lesson_id);
    }
    let json = serde_json::to_string(&stats).unwrap();
    let _ = db.execute(
        "UPDATE users SET stats_json = ?1 WHERE id = ?2",
        params![json, claims.sub],
    );
    (StatusCode::OK, Json(stats)).into_response()
}

async fn get_hands(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let Some(claims) = extract_claims(&headers, &state.secrets.jwt_secret) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let db = state.db.lock();
    let mut stmt = db
        .prepare(
            "SELECT record_json FROM hand_records WHERE user_id = ?1 ORDER BY created_at DESC LIMIT 80",
        )
        .unwrap();
    let rows = stmt
        .query_map(params![claims.sub], |r| r.get::<_, String>(0))
        .unwrap();
    let mut records: Vec<HandRecord> = Vec::new();
    for s in rows.flatten() {
        if let Ok(rec) = serde_json::from_str(&s) {
            records.push(rec);
        }
    }
    (StatusCode::OK, Json(records)).into_response()
}

async fn record_hand_internal(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<RecordHandInternalReq>,
) -> Response {
    if !verify_internal_secret(&headers, &state.secrets.internal_secret) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let db = state.db.lock();
    let existing: Option<String> = db
        .query_row(
            "SELECT stats_json FROM users WHERE id = ?1",
            params![req.user_id],
            |r| r.get(0),
        )
        .ok();
    let Some(stats_str) = existing else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let mut stats: SessionStats = serde_json::from_str(&stats_str).unwrap_or_default();
    stats.total_hands += 1;
    stats.hero_net_chips += req.record.hero_net_chips;
    stats.hero_hud.hands_played += 1;
    if req.record.hero_net_chips > 0 {
        stats.hero_hud.hands_won += 1;
    }
    // Check hero vpip/pfr from action log
    let mut saw_vpip = false;
    let mut saw_pfr = false;
    for evt in &req.record.action_log {
        if evt.is_hero && evt.street == poker_core::Street::Preflop {
            match evt.action {
                poker_core::PlayerAction::Call => saw_vpip = true,
                poker_core::PlayerAction::Raise(_) | poker_core::PlayerAction::AllIn => {
                    saw_vpip = true;
                    saw_pfr = true;
                }
                _ => {}
            }
        }
        if evt.is_hero && evt.street > poker_core::Street::Preflop {
            match evt.action {
                poker_core::PlayerAction::Bet(_)
                | poker_core::PlayerAction::Raise(_)
                | poker_core::PlayerAction::AllIn => stats.hero_hud.bets_and_raises += 1,
                poker_core::PlayerAction::Call => stats.hero_hud.calls += 1,
                _ => {}
            }
        }
    }
    if saw_vpip {
        stats.hero_hud.vpip_hands += 1;
    }
    if saw_pfr {
        stats.hero_hud.pfr_hands += 1;
    }
    if !req.record.community_cards.is_empty() {
        stats.hero_hud.saw_flop += 1;
    }

    for g in &req.record.hero_grades {
        stats.decision_grades.push(g.clone());
    }
    if stats.decision_grades.len() > 250 {
        let drain_n = stats.decision_grades.len() - 250;
        stats.decision_grades.drain(..drain_n);
    }
    stats.bankroll_history.push(BankrollPoint {
        hand_number: stats.total_hands as u64,
        cumulative_net_chips: stats.hero_net_chips,
    });
    if stats.bankroll_history.len() > 200 {
        let drain_n = stats.bankroll_history.len() - 200;
        stats.bankroll_history.drain(..drain_n);
    }

    for delta in req.winrate_deltas {
        if let Some(existing_row) = stats.player_winrates.iter_mut().find(|r| r.id == delta.id) {
            existing_row.hands_played += 1;
            if delta.won {
                existing_row.hands_won += 1;
            }
            existing_row.net_chips += delta.net_chips;
        } else {
            stats.player_winrates.push(PlayerWinrateRecord {
                id: delta.id,
                name: delta.name,
                archetype_tag: delta.archetype_tag,
                is_hero: delta.is_hero,
                hands_played: 1,
                hands_won: if delta.won { 1 } else { 0 },
                net_chips: delta.net_chips,
            });
        }
    }
    stats.player_winrates.sort_by(|a, b| b.net_chips.cmp(&a.net_chips));

    let stats_updated = serde_json::to_string(&stats).unwrap();
    let rec_json = serde_json::to_string(&req.record).unwrap();
    let _ = db.execute(
        "UPDATE users SET stats_json = ?1 WHERE id = ?2",
        params![stats_updated, req.user_id],
    );
    let _ = db.execute(
        "INSERT OR REPLACE INTO hand_records (id, user_id, hand_number, record_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            req.record.id.to_string(),
            req.user_id,
            req.record.hand_number as i64,
            rec_json,
            req.record.timestamp.to_rfc3339()
        ],
    );
    // Keep most recent 100 hand records per user
    let _ = db.execute(
        "DELETE FROM hand_records WHERE user_id = ?1 AND id NOT IN (
            SELECT id FROM hand_records WHERE user_id = ?1 ORDER BY created_at DESC LIMIT 100
         )",
        params![req.user_id],
    );

    let _unused: Option<DecisionGrade> = None;
    (StatusCode::OK, Json(stats)).into_response()
}
