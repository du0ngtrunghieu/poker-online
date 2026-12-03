use axum::body::Body;
use axum::extract::ws::{Message as AxumWsMsg, WebSocket, WebSocketUpgrade};
use axum::extract::{OriginalUri, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use service_common::{init_tracing, maybe_run_healthcheck};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message as TungMsg;
use tower_http::compression::CompressionLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;

struct GatewayState {
    http: reqwest::Client,
    auth_url: String,
    game_url: String,
    game_ws_url: String,
    ai_url: String,
}

#[tokio::main]
async fn main() {
    if let Some(code) = maybe_run_healthcheck(8080) {
        std::process::exit(code);
    }
    init_tracing("gateway-service");

    let auth_url = std::env::var("AUTH_SERVICE_URL").unwrap_or_else(|_| "http://poker-auth:4001".into());
    let game_url = std::env::var("GAME_SERVICE_URL").unwrap_or_else(|_| "http://poker-game:4002".into());
    let game_ws_url = std::env::var("GAME_WS_URL").unwrap_or_else(|_| {
        game_url
            .replacen("http://", "ws://", 1)
            .replacen("https://", "wss://", 1)
    });
    let ai_url = std::env::var("AI_SERVICE_URL").unwrap_or_else(|_| "http://poker-ai:4003".into());
    let static_dir = PathBuf::from(
        std::env::var("STATIC_DIR").unwrap_or_else(|_| "/app/web/dist".into()),
    );

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(25))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("gateway http client");

    let state = Arc::new(GatewayState {
        http,
        auth_url,
        game_url,
        game_ws_url,
        ai_url,
    });

    let index_file = static_dir.join("index.html");
    let spa_service = ServeDir::new(&static_dir).not_found_service(ServeFile::new(index_file));

    let csp = HeaderValue::from_static(
        "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' ws: wss: https:; frame-ancestors 'self'; base-uri 'self'; form-action 'self'",
    );

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/api/auth/{*path}", any(proxy_auth))
        .route("/api/stats/{*path}", any(proxy_auth))
        .route("/api/hands", any(proxy_auth))
        .route("/api/hands/{*path}", any(proxy_auth))
        .route("/api/rooms", any(proxy_game))
        .route("/api/rooms/{*path}", any(proxy_game))
        .route("/api/ai/{*path}", any(proxy_ai))
        .route("/ws/{*path}", get(proxy_ws))
        .fallback_service(spa_service)
        .layer(RequestBodyLimitLayer::new(1024 * 1024))
        .layer(CompressionLayer::new())
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("content-security-policy"),
            csp,
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-frame-options"),
            HeaderValue::from_static("SAMEORIGIN"),
        ))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("bind gateway-service");
    tracing::info!(port, static_dir = %static_dir.display(), "gateway-service listening");
    axum::serve(listener, app).await.expect("serve gateway-service");
}

async fn healthz(State(state): State<Arc<GatewayState>>) -> Response {
    let check = |url: String| {
        let client = state.http.clone();
        async move {
            client
                .get(format!("{url}/healthz"))
                .timeout(Duration::from_secs(2))
                .send()
                .await
                .map(|r| r.status().is_success())
                .unwrap_or(false)
        }
    };
    let (auth_ok, game_ok, ai_ok) = tokio::join!(
        check(state.auth_url.clone()),
        check(state.game_url.clone()),
        check(state.ai_url.clone()),
    );
    let all_ok = auth_ok && game_ok && ai_ok;
    let status = if all_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(serde_json::json!({
            "status": if all_ok { "ok" } else { "degraded" },
            "services": {
                "auth": auth_ok,
                "game": game_ok,
                "ai": ai_ok
            }
        })),
    )
        .into_response()
}

async fn proxy_auth(State(state): State<Arc<GatewayState>>, req: Request<Body>) -> Response {
    forward_http(&state.http, &state.auth_url, req).await
}

async fn proxy_game(State(state): State<Arc<GatewayState>>, req: Request<Body>) -> Response {
    forward_http(&state.http, &state.game_url, req).await
}

async fn proxy_ai(State(state): State<Arc<GatewayState>>, req: Request<Body>) -> Response {
    forward_http(&state.http, &state.ai_url, req).await
}

async fn forward_http(client: &reqwest::Client, base_url: &str, req: Request<Body>) -> Response {
    let method: Method = req.method().clone();
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");
    let target = format!("{base_url}{path_and_query}");

    let headers = req.headers().clone();
    let Ok(body_bytes) = axum::body::to_bytes(req.into_body(), 1024 * 1024).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };

    let mut out_req = client.request(method, &target);
    for (name, val) in headers.iter() {
        let lower = name.as_str().to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "host" | "connection" | "keep-alive" | "transfer-encoding" | "upgrade" | "content-length" | "x-internal-secret"
        ) {
            continue;
        }
        out_req = out_req.header(name, val);
    }
    if !body_bytes.is_empty() {
        out_req = out_req.body(body_bytes);
    }

    match out_req.send().await {
        Ok(resp) => {
            let status = resp.status();
            let resp_headers = resp.headers().clone();
            let bytes = resp.bytes().await.unwrap_or_default();
            let mut builder = Response::builder().status(status);
            if let Some(hm) = builder.headers_mut() {
                for (k, v) in resp_headers.iter() {
                    let lower = k.as_str().to_ascii_lowercase();
                    if matches!(lower.as_str(), "transfer-encoding" | "connection" | "content-length") {
                        continue;
                    }
                    hm.append(k, v.clone());
                }
            }
            builder.body(Body::from(bytes)).unwrap_or_else(|_| StatusCode::BAD_GATEWAY.into_response())
        }
        Err(err) => {
            tracing::warn!(target = %target, error = %err, "upstream proxy error");
            (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({"error": "Dịch vụ backend tạm thời không phản hồi"})),
            )
                .into_response()
        }
    }
}

async fn proxy_ws(
    State(state): State<Arc<GatewayState>>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let pq = uri.path_and_query().map(|x| x.as_str()).unwrap_or("/ws");
    let upstream_url = format!("{}{}", state.game_ws_url, pq);
    let cookie = headers
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let auth = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    ws.max_frame_size(16 * 1024)
        .max_message_size(32 * 1024)
        .on_upgrade(move |client_ws| bridge_ws(client_ws, upstream_url, cookie, auth))
}

async fn bridge_ws(
    client_ws: WebSocket,
    upstream_url: String,
    cookie: Option<String>,
    auth: Option<String>,
) {
    let Ok(mut req) = upstream_url.into_client_request() else {
        return;
    };
    if let Some(c) = cookie {
        if let Ok(hv) = HeaderValue::from_str(&c) {
            req.headers_mut().insert("cookie", hv);
        }
    }
    if let Some(a) = auth {
        if let Ok(hv) = HeaderValue::from_str(&a) {
            req.headers_mut().insert("authorization", hv);
        }
    }

    let Ok((upstream_ws, _)) = tokio_tungstenite::connect_async(req).await else {
        return;
    };

    let (mut client_tx, mut client_rx) = client_ws.split();
    let (mut up_tx, mut up_rx) = upstream_ws.split();

    let c_to_u = async {
        while let Some(Ok(msg)) = client_rx.next().await {
            let mapped = match msg {
                AxumWsMsg::Text(t) => TungMsg::Text(t.to_string().into()),
                AxumWsMsg::Binary(b) => TungMsg::Binary(b),
                AxumWsMsg::Ping(p) => TungMsg::Ping(p),
                AxumWsMsg::Pong(p) => TungMsg::Pong(p),
                AxumWsMsg::Close(_) => {
                    let _ = up_tx.send(TungMsg::Close(None)).await;
                    break;
                }
            };
            if up_tx.send(mapped).await.is_err() {
                break;
            }
        }
    };

    let u_to_c = async {
        while let Some(Ok(msg)) = up_rx.next().await {
            let mapped = match msg {
                TungMsg::Text(t) => AxumWsMsg::Text(t.to_string().into()),
                TungMsg::Binary(b) => AxumWsMsg::Binary(b),
                TungMsg::Ping(p) => AxumWsMsg::Ping(p),
                TungMsg::Pong(p) => AxumWsMsg::Pong(p),
                TungMsg::Close(_) => {
                    let _ = client_tx.send(AxumWsMsg::Close(None)).await;
                    break;
                }
                TungMsg::Frame(_) => continue,
            };
            if client_tx.send(mapped).await.is_err() {
                break;
            }
        }
    };

    tokio::select! {
        _ = c_to_u => {},
        _ = u_to_c => {},
    }
}
