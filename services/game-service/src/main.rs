mod room;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use dashmap::DashMap;
use futures_util::{SinkExt, StreamExt};
use poker_core::{BotAggressionLevel, BotSpeed, BotThinkingMode, DrillMode, TableSize};
use rand::Rng;
use room::{spawn_room_actor, ClientWsMessage, RoomCommand, RoomConfigInit, RoomSummary};
use serde::Deserialize;
use service_common::{
    extract_claims, init_tracing, maybe_run_healthcheck, sanitize_display_name, verify_jwt,
    RuntimeSecrets,
};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tower_http::limit::RequestBodyLimitLayer;
use uuid::Uuid;

struct GameAppState {
    rooms: DashMap<String, mpsc::UnboundedSender<RoomCommand>>,
    secrets: RuntimeSecrets,
    http: reqwest::Client,
    ai_service_url: String,
    auth_service_url: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateRoomReq {
    name: Option<String>,
    #[serde(default)]
    pin: Option<String>,
    #[serde(default)]
    table_size: TableSize,
    #[serde(default = "default_true")]
    auto_fill_bots: bool,
    #[serde(default)]
    drill_mode: DrillMode,
    #[serde(default)]
    bot_thinking_mode: BotThinkingMode,
    #[serde(default)]
    bot_aggression: BotAggressionLevel,
    #[serde(default)]
    bot_speed: BotSpeed,
    #[serde(default)]
    auto_deal_next_hand: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuickJoinReq {
    #[serde(default)]
    table_size: TableSize,
    #[serde(default)]
    drill_mode: DrillMode,
    #[serde(default)]
    bot_thinking_mode: BotThinkingMode,
    #[serde(default)]
    solo_practice: bool,
}

#[derive(Debug, Deserialize)]
struct WsQuery {
    token: Option<String>,
    pin: Option<String>,
    spectate: Option<bool>,
}

#[tokio::main]
async fn main() {
    if let Some(code) = maybe_run_healthcheck(4002) {
        std::process::exit(code);
    }
    init_tracing("game-service");
    let secrets = RuntimeSecrets::from_env();
    let ai_service_url =
        std::env::var("AI_SERVICE_URL").unwrap_or_else(|_| "http://poker-ai:4003".into());
    let auth_service_url =
        std::env::var("AUTH_SERVICE_URL").unwrap_or_else(|_| "http://poker-auth:4001".into());
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .expect("game http client");

    let state = Arc::new(GameAppState {
        rooms: DashMap::new(),
        secrets,
        http,
        ai_service_url,
        auth_service_url,
    });

    // Seed 3 always-ready public rooms (auto-filled with smart BotAI!)
    seed_featured_rooms(&state);

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/api/rooms", get(list_rooms).post(create_room))
        .route("/api/rooms/quick-join", post(quick_join))
        .route("/api/rooms/{code}", get(get_room))
        .route("/ws/rooms/{code}", get(ws_room_handler))
        .layer(RequestBodyLimitLayer::new(256 * 1024))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4002);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("bind game-service");
    tracing::info!(port, "game-service listening");
    axum::serve(listener, app).await.expect("serve game-service");
}

fn seed_featured_rooms(state: &GameAppState) {
    let featured = [
        ("SAIGON9", "Sới $5/$10 Sài Gòn (9-Max)", TableSize::Nine, BotThinkingMode::SmartHybrid, BotAggressionLevel::AggressiveBluff),
        ("PRO8MAX", "Bàn Pro GTO $5/$10 (8-Max)", TableSize::Eight, BotThinkingMode::FullProAI, BotAggressionLevel::AggressiveBluff),
        ("FULL10M", "Sới Đông Vui 10-Max", TableSize::Ten, BotThinkingMode::SmartHybrid, BotAggressionLevel::Balanced),
    ];
    for (code, name, table_size, thinking, agg) in featured {
        let tx = spawn_room_actor(
            RoomConfigInit {
                code: code.to_string(),
                name: name.to_string(),
                host_user_id: None,
                host_name: "Casino Host".into(),
                pin: None,
                is_solo_practice: false,
                table_size,
                auto_fill_bots: true,
                drill_mode: DrillMode::StandardCash,
                bot_thinking_mode: thinking,
                bot_aggression: agg,
                bot_speed: BotSpeed::Normal,
                auto_deal_next_hand: false,
            },
            state.http.clone(),
            state.ai_service_url.clone(),
            state.auth_service_url.clone(),
            state.secrets.internal_secret.clone(),
        );
        state.rooms.insert(code.to_string(), tx);
    }
}

fn generate_room_code() -> String {
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..6)
        .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
        .collect()
}

async fn healthz() -> &'static str {
    "ok"
}

async fn list_rooms(State(state): State<Arc<GameAppState>>) -> Response {
    let entries: Vec<(String, mpsc::UnboundedSender<RoomCommand>)> = state
        .rooms
        .iter()
        .map(|e| (e.key().clone(), e.value().clone()))
        .collect();
    let mut summaries = Vec::with_capacity(entries.len());
    for (_code, tx) in entries {
        let (rtx, rrx) = oneshot::channel();
        if tx.send(RoomCommand::GetSummary { reply: rtx }).is_ok() {
            if let Ok(Ok(sum)) = tokio::time::timeout(Duration::from_millis(500), rrx).await {
                if !sum.is_solo_practice {
                    summaries.push(sum);
                }
            }
        }
    }
    summaries.sort_by(|a, b| {
        b.human_count
            .cmp(&a.human_count)
            .then_with(|| a.code.cmp(&b.code))
    });
    (StatusCode::OK, Json(summaries)).into_response()
}

async fn get_room(State(state): State<Arc<GameAppState>>, Path(code): Path<String>) -> Response {
    let upper = code.trim().to_uppercase();
    let Some(tx) = state.rooms.get(&upper).map(|r| r.clone()) else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "Không tìm thấy phòng chơi"})),
        )
            .into_response();
    };
    let (rtx, rrx) = oneshot::channel();
    if tx.send(RoomCommand::GetSummary { reply: rtx }).is_ok() {
        if let Ok(Ok(sum)) = tokio::time::timeout(Duration::from_millis(500), rrx).await {
            return (StatusCode::OK, Json(sum)).into_response();
        }
    }
    StatusCode::SERVICE_UNAVAILABLE.into_response()
}

async fn create_room(
    State(state): State<Arc<GameAppState>>,
    headers: HeaderMap,
    Json(req): Json<CreateRoomReq>,
) -> Response {
    let claims = extract_claims(&headers, &state.secrets.jwt_secret);
    let host_user_id = claims.as_ref().map(|c| c.sub.clone());
    let host_name = claims
        .as_ref()
        .map(|c| c.display_name.clone())
        .unwrap_or_else(|| "Chủ Bàn".into());

    let code = loop {
        let c = generate_room_code();
        if !state.rooms.contains_key(&c) {
            break c;
        }
    };
    let room_name = req
        .name
        .as_deref()
        .map(|n| sanitize_display_name(n, "Sới $5/$10 Anh Em"))
        .unwrap_or_else(|| format!("Sới $5/$10 — {host_name}"));

    let tx = spawn_room_actor(
        RoomConfigInit {
            code: code.clone(),
            name: room_name,
            host_user_id,
            host_name,
            pin: req.pin,
            is_solo_practice: false,
            table_size: req.table_size,
            auto_fill_bots: req.auto_fill_bots,
            drill_mode: req.drill_mode,
            bot_thinking_mode: req.bot_thinking_mode,
            bot_aggression: req.bot_aggression,
            bot_speed: req.bot_speed,
            auto_deal_next_hand: req.auto_deal_next_hand,
        },
        state.http.clone(),
        state.ai_service_url.clone(),
        state.auth_service_url.clone(),
        state.secrets.internal_secret.clone(),
    );

    let (rtx, rrx) = oneshot::channel();
    let _ = tx.send(RoomCommand::GetSummary { reply: rtx });
    state.rooms.insert(code, tx);

    if let Ok(Ok(sum)) = tokio::time::timeout(Duration::from_millis(500), rrx).await {
        return (StatusCode::CREATED, Json(sum)).into_response();
    }
    StatusCode::INTERNAL_SERVER_ERROR.into_response()
}

async fn quick_join(
    State(state): State<Arc<GameAppState>>,
    headers: HeaderMap,
    Json(req): Json<QuickJoinReq>,
) -> Response {
    if !req.solo_practice && req.drill_mode == DrillMode::StandardCash {
        // Prefer joining a public room with open bot seats matching table_size
        let entries: Vec<mpsc::UnboundedSender<RoomCommand>> =
            state.rooms.iter().map(|e| e.value().clone()).collect();
        let mut best: Option<RoomSummary> = None;
        for tx in entries {
            let (rtx, rrx) = oneshot::channel();
            if tx.send(RoomCommand::GetSummary { reply: rtx }).is_ok() {
                if let Ok(Ok(sum)) = tokio::time::timeout(Duration::from_millis(300), rrx).await {
                    if !sum.is_private
                        && !sum.is_solo_practice
                        && sum.table_size == req.table_size
                        && sum.human_count < sum.table_size.count()
                    {
                        if best
                            .as_ref()
                            .map(|b| sum.human_count > b.human_count)
                            .unwrap_or(true)
                        {
                            best = Some(sum);
                        }
                    }
                }
            }
        }
        if let Some(found) = best {
            return (StatusCode::OK, Json(found)).into_response();
        }
    }

    // Create a dedicated room (solo practice / custom drill / overflow table)
    let claims = extract_claims(&headers, &state.secrets.jwt_secret);
    let host_user_id = claims.as_ref().map(|c| c.sub.clone());
    let host_name = claims
        .as_ref()
        .map(|c| c.display_name.clone())
        .unwrap_or_else(|| "Bạn (Hero)".into());
    let code = loop {
        let c = generate_room_code();
        if !state.rooms.contains_key(&c) {
            break c;
        }
    };
    let name = if req.solo_practice {
        format!("Bàn Luyện Tập — {host_name}")
    } else {
        format!("Sới $5/$10 ({}-Max)", req.table_size.count())
    };
    let tx = spawn_room_actor(
        RoomConfigInit {
            code: code.clone(),
            name,
            host_user_id,
            host_name,
            pin: None,
            is_solo_practice: req.solo_practice,
            table_size: req.table_size,
            auto_fill_bots: true,
            drill_mode: req.drill_mode,
            bot_thinking_mode: req.bot_thinking_mode,
            bot_aggression: BotAggressionLevel::AggressiveBluff,
            bot_speed: BotSpeed::Normal,
            auto_deal_next_hand: false,
        },
        state.http.clone(),
        state.ai_service_url.clone(),
        state.auth_service_url.clone(),
        state.secrets.internal_secret.clone(),
    );
    let (rtx, rrx) = oneshot::channel();
    let _ = tx.send(RoomCommand::GetSummary { reply: rtx });
    state.rooms.insert(code, tx);

    if let Ok(Ok(sum)) = tokio::time::timeout(Duration::from_millis(500), rrx).await {
        return (StatusCode::OK, Json(sum)).into_response();
    }
    StatusCode::INTERNAL_SERVER_ERROR.into_response()
}

async fn ws_room_handler(
    State(state): State<Arc<GameAppState>>,
    Path(code): Path<String>,
    Query(q): Query<WsQuery>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let upper = code.trim().to_uppercase();
    let Some(room_tx) = state.rooms.get(&upper).map(|r| r.clone()) else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "Phòng không tồn tại"})),
        )
            .into_response();
    };

    let claims = extract_claims(&headers, &state.secrets.jwt_secret).or_else(|| {
        q.token
            .as_deref()
            .and_then(|t| verify_jwt(t, &state.secrets.jwt_secret))
    });
    let Some(claims) = claims else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "Cần xác thực phiên trước khi vào bàn"})),
        )
            .into_response();
    };

    let pin = q.pin;
    let spectate = q.spectate.unwrap_or(false);

    ws.max_frame_size(16 * 1024)
        .max_message_size(32 * 1024)
        .on_upgrade(move |socket| {
            handle_ws_connection(
                socket,
                room_tx,
                claims.sub,
                claims.display_name,
                pin,
                spectate,
            )
        })
}

async fn handle_ws_connection(
    socket: WebSocket,
    room_tx: mpsc::UnboundedSender<RoomCommand>,
    user_id: String,
    display_name: String,
    pin: Option<String>,
    prefer_spectate: bool,
) {
    let conn_id = Uuid::new_v4();
    let (out_tx, mut out_rx) = mpsc::unbounded_channel();

    if room_tx
        .send(RoomCommand::Connect {
            conn_id,
            user_id,
            display_name,
            pin,
            prefer_spectate,
            tx: out_tx,
        })
        .is_err()
    {
        return;
    }

    let (mut ws_tx, mut ws_rx) = socket.split();

    let send_task = tokio::spawn(async move {
        while let Some(msg) = out_rx.recv().await {
            if let Ok(text) = serde_json::to_string(&msg) {
                if ws_tx.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    while let Some(Ok(frame)) = ws_rx.next().await {
        match frame {
            Message::Text(txt) => {
                if let Ok(client_msg) = serde_json::from_str::<ClientWsMessage>(&txt) {
                    if room_tx
                        .send(RoomCommand::ClientMsg {
                            conn_id,
                            msg: client_msg,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }

    let _ = room_tx.send(RoomCommand::Disconnect { conn_id });
    send_task.abort();
}
