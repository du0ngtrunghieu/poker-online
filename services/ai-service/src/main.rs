use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use parking_lot::Mutex;
use poker_core::{
    AICoach, AITextFormatter, BotAI, BotAggressionLevel, BotSpeed, BotThinkingMode, Card,
    CoachAdvice, EquityCalculatorService, GameState, HandRecord, HandReviewer, LegalActions,
    OpponentRangeModel, PokerAcademy, PreflopRanges, Position, SessionStats, TableSize,
    VillainRangePreset,
};
use serde::{Deserialize, Serialize};
use service_common::{
    init_tracing, maybe_run_healthcheck, redact_secrets, validate_outbound_https_url,
    verify_internal_secret, RuntimeSecrets,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tower_http::limit::RequestBodyLimitLayer;

struct CacheEntry {
    text: String,
    created: Instant,
}

struct AiAppState {
    secrets: RuntimeSecrets,
    http: reqwest::Client,
    cache: Mutex<HashMap<String, CacheEntry>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BotDecideReq {
    state: GameState,
    seat_index: usize,
    legal: LegalActions,
    aggression: BotAggressionLevel,
    thinking_mode: BotThinkingMode,
    speed: BotSpeed,
    seed: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CoachReq {
    state: GameState,
    seat_index: usize,
    legal: LegalActions,
    #[serde(default = "default_iters")]
    iterations: usize,
}

fn default_iters() -> usize {
    1000
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EquityReq {
    hero_cards: Vec<String>,
    board_cards: Vec<String>,
    villain_preset: VillainRangePreset,
    #[serde(default)]
    villain_specific_cards: Vec<String>,
    #[serde(default = "default_opps")]
    opponent_count: usize,
    #[serde(default = "default_pot")]
    pot_chips: i64,
    #[serde(default)]
    to_call_chips: i64,
    #[serde(default = "default_eq_iters")]
    iterations: usize,
}

fn default_opps() -> usize {
    1
}
fn default_pot() -> i64 {
    120
}
fn default_eq_iters() -> usize {
    4000
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReviewReq {
    record: HandRecord,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AcademyReq {
    #[serde(default)]
    stats: SessionStats,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RangeReq {
    position: Position,
    table_size: TableSize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AskAiReq {
    question: String,
    context: String,
    #[serde(default)]
    advice: Option<CoachAdvice>,
    #[serde(default)]
    llm_endpoint: Option<String>,
    #[serde(default)]
    llm_model: Option<String>,
    #[serde(default)]
    llm_api_key: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AskAiRes {
    text: String,
    blocks: Vec<poker_core::AITextBlock>,
    source: String,
    cached: bool,
}

#[tokio::main]
async fn main() {
    if let Some(code) = maybe_run_healthcheck(4003) {
        std::process::exit(code);
    }
    init_tracing("ai-service");
    let secrets = RuntimeSecrets::from_env();
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("PokerTrainerOnline/1.0")
        .build()
        .expect("reqwest client");

    let state = Arc::new(AiAppState {
        secrets,
        http,
        cache: Mutex::new(HashMap::new()),
    });

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/internal/bot-decide", post(bot_decide_internal))
        .route("/api/ai/coach", post(coach_endpoint))
        .route("/api/ai/equity", post(equity_endpoint))
        .route("/api/ai/review", post(review_endpoint))
        .route("/api/ai/academy", post(academy_endpoint))
        .route("/api/ai/range", post(range_endpoint))
        .route("/api/ai/ask", post(ask_ai_endpoint))
        .layer(RequestBodyLimitLayer::new(512 * 1024))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4003);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("bind ai-service");
    tracing::info!(port, "ai-service listening");
    axum::serve(listener, app).await.expect("serve ai-service");
}

async fn healthz() -> &'static str {
    "ok"
}

fn rebuild_range_model(state: &GameState) -> OpponentRangeModel {
    let mut rm = OpponentRangeModel::default();
    rm.reset_for_players(&state.players);
    let mut preflop_raises = 0u32;
    for evt in &state.action_log {
        if let Some(p) = state.player(evt.seat_index) {
            rm.update_after_action(
                p,
                evt.action,
                evt.street,
                &state.community_cards,
                preflop_raises,
            );
            if evt.street == poker_core::Street::Preflop
                && matches!(
                    evt.action,
                    poker_core::PlayerAction::Raise(_) | poker_core::PlayerAction::AllIn
                )
            {
                preflop_raises += 1;
            }
        }
    }
    rm
}

async fn bot_decide_internal(
    State(state): State<Arc<AiAppState>>,
    headers: HeaderMap,
    Json(req): Json<BotDecideReq>,
) -> Response {
    if !verify_internal_secret(&headers, &state.secrets.internal_secret) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let decision = tokio::task::spawn_blocking(move || {
        let rm = rebuild_range_model(&req.state);
        BotAI::decide(
            &req.state,
            req.seat_index,
            &req.legal,
            &rm,
            req.aggression,
            req.thinking_mode,
            req.speed,
            req.seed,
        )
    })
    .await
    .unwrap();
    (StatusCode::OK, Json(decision)).into_response()
}

async fn coach_endpoint(Json(req): Json<CoachReq>) -> Response {
    let iters = req.iterations.clamp(250, 1500);
    let advice = tokio::task::spawn_blocking(move || {
        let rm = rebuild_range_model(&req.state);
        AICoach::analyze_spot(&req.state, req.seat_index, &req.legal, &rm, iters)
    })
    .await
    .ok()
    .flatten();

    match advice {
        Some(a) => (StatusCode::OK, Json(a)).into_response(),
        None => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Không đủ dữ liệu bài để phân tích"})),
        )
            .into_response(),
    }
}

async fn equity_endpoint(Json(req): Json<EquityReq>) -> Response {
    let hero: Vec<Card> = req
        .hero_cards
        .iter()
        .filter_map(|s| Card::from_notation(s))
        .collect();
    if hero.len() != 2 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Cần chọn đúng 2 lá bài Hero"})),
        )
            .into_response();
    }
    let board: Vec<Card> = req
        .board_cards
        .iter()
        .filter_map(|s| Card::from_notation(s))
        .collect();
    let villain: Vec<Card> = req
        .villain_specific_cards
        .iter()
        .filter_map(|s| Card::from_notation(s))
        .collect();

    let report = tokio::task::spawn_blocking(move || {
        EquityCalculatorService::calculate(
            &hero,
            &board,
            req.villain_preset,
            &villain,
            req.opponent_count,
            req.pot_chips,
            req.to_call_chips,
            req.iterations,
        )
    })
    .await
    .unwrap();

    (StatusCode::OK, Json(report)).into_response()
}

async fn review_endpoint(Json(req): Json<ReviewReq>) -> Response {
    let report = HandReviewer::review(&req.record);
    (StatusCode::OK, Json(report)).into_response()
}

async fn academy_endpoint(Json(req): Json<AcademyReq>) -> Response {
    let plan = PokerAcademy::build_learning_plan(&req.stats);
    (StatusCode::OK, Json(plan)).into_response()
}

async fn range_endpoint(Json(req): Json<RangeReq>) -> Response {
    let cells = PreflopRanges::build_chart_matrix(req.position, req.table_size);
    (StatusCode::OK, Json(cells)).into_response()
}

async fn ask_ai_endpoint(
    State(state): State<Arc<AiAppState>>,
    Json(req): Json<AskAiReq>,
) -> Response {
    let cache_key = format!("{}|{}", req.question.trim(), req.context.trim());
    {
        let mut guard = state.cache.lock();
        guard.retain(|_, v| v.created.elapsed() < Duration::from_secs(1800));
        if let Some(hit) = guard.get(&cache_key) {
            let blocks = AITextFormatter::parse(&hit.text);
            return (
                StatusCode::OK,
                Json(AskAiRes {
                    text: hit.text.clone(),
                    blocks,
                    source: "Cache 0ms".into(),
                    cached: true,
                }),
            )
                .into_response();
        }
    }

    // Optional external OpenAI-compatible HTTPS endpoint (with strict SSRF & secret redaction)
    if let (Some(ep), Some(api_key)) = (req.llm_endpoint.as_deref(), req.llm_api_key.as_deref()) {
        if !ep.trim().is_empty() && !api_key.trim().is_empty() {
            match validate_outbound_https_url(ep) {
                Ok(parsed) => {
                    let model = req
                        .llm_model
                        .as_deref()
                        .filter(|m| !m.trim().is_empty())
                        .unwrap_or("gpt-4o-mini");
                    let payload = serde_json::json!({
                        "model": model,
                        "temperature": 0.3,
                        "max_tokens": 350,
                        "messages": [
                            {
                                "role": "system",
                                "content": "Bạn là huấn luyện viên Poker GTO/Exploitative chuyên bàn Full-Ring $5/$10. Trả lời ngắn gọn 3-4 gạch đầu dòng, KHÔNG dùng markdown ** hay #."
                            },
                            {
                                "role": "user",
                                "content": format!("Context:\n{}\n\nCâu hỏi: {}", req.context, req.question)
                            }
                        ]
                    });
                    if let Ok(resp) = state
                        .http
                        .post(parsed)
                        .bearer_auth(api_key.trim())
                        .json(&payload)
                        .send()
                        .await
                    {
                        if resp.status().is_success() {
                            if let Ok(val) = resp.json::<serde_json::Value>().await {
                                if let Some(text) = val["choices"][0]["message"]["content"].as_str()
                                {
                                    let safe = redact_secrets(text, Some(api_key));
                                    let blocks = AITextFormatter::parse(&safe);
                                    cache_put(&state, cache_key, safe.clone());
                                    return (
                                        StatusCode::OK,
                                        Json(AskAiRes {
                                            text: safe,
                                            blocks,
                                            source: format!("LLM · {model}"),
                                            cached: false,
                                        }),
                                    )
                                        .into_response();
                                }
                            }
                        }
                    }
                }
                Err(msg) => {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({"error": msg})),
                    )
                        .into_response();
                }
            }
        }
    }

    // Built-in zero-latency expert GTO tactical engine fallback
    let reply = synthesize_expert_reply(&req.question, &req.context, req.advice.as_ref());
    let blocks = AITextFormatter::parse(&reply);
    cache_put(&state, cache_key, reply.clone());
    (
        StatusCode::OK,
        Json(AskAiRes {
            text: reply,
            blocks,
            source: "GTO Engine (Local)".into(),
            cached: false,
        }),
    )
        .into_response()
}

fn cache_put(state: &AiAppState, key: String, text: String) {
    let mut guard = state.cache.lock();
    if guard.len() >= 180 {
        guard.clear();
    }
    guard.insert(
        key,
        CacheEntry {
            text,
            created: Instant::now(),
        },
    );
}

fn synthesize_expert_reply(question: &str, context: &str, advice: Option<&CoachAdvice>) -> String {
    let q = question.to_lowercase();
    if let Some(adv) = advice {
        if q.contains("odds") || q.contains("outs") || q.contains("toán") {
            return format!(
                "- Toán học cốt lõi: {}\n- Hiệu suất SPR & MDF: SPR hiện tại {:.1}, MDF {:.0}%, số Outs bài chờ = {}.\n- Kết luận EV: {} ({}).",
                adv.step3_math_and_odds,
                adv.spr,
                adv.mdf_pct,
                adv.outs_count,
                adv.step5_recommendation_title,
                adv.frequency_mix
            );
        }
        if q.contains("range") || q.contains("đối thủ") || q.contains("khai thác") {
            return format!(
                "- Đọc Range đối thủ: {}\n- Bối cảnh vị trí: {}\n- Kế hoạch khai thác: Ưu tiên {} để tối đa EV trước nhóm bài thực tế của đối thủ.",
                adv.step4_opponent_reads.replace('\n', " | "),
                adv.step1_position_context,
                adv.recommended_action.short_label(0)
            );
        }
        return format!(
            "- Hành động tối ưu: {} ({})\n- Lý do chính: {}\n- Sức mạnh & Mặt bài: {}\n- Mẹo vòng sau: Giữ kỷ luật theo SPR {:.1} và chỉ bắn value dày khi Equity giữ trên {:.0}%.",
            adv.step5_recommendation_title,
            adv.frequency_mix,
            adv.step5_recommendation_body,
            adv.step2_hand_and_board,
            adv.spr,
            (adv.pot_odds_pct + 8.0).min(65.0)
        );
    }

    format!(
        "- Phân tích thế bài: {}\n- Nguyên tắc Full-Ring $5/$10: Ưu tiên vị trí (IP), kiểm soát pot với bài trung bình và value bet mạnh khi gặp Calling Station.\n- Kế hoạch vòng tới: Định giá theo Pot Odds & số Outs thực tế (Quy tắc 2-4) thay vì đoán cảm tính.",
        context.lines().next().unwrap_or("Thế bài No-Limit Hold'em $5/$10")
    )
}
