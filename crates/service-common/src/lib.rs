use axum::http::HeaderMap;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::{IpAddr, TcpStream, ToSocketAddrs};
use std::time::Duration as StdDuration;
use subtle::ConstantTimeEq;

pub const SESSION_COOKIE_NAME: &str = "poker_session";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JwtClaims {
    pub sub: String,
    pub username: String,
    pub display_name: String,
    pub is_guest: bool,
    pub iat: i64,
    pub exp: i64,
}

#[derive(Debug, Clone)]
pub struct RuntimeSecrets {
    pub jwt_secret: String,
    pub internal_secret: String,
    pub is_production: bool,
}

impl RuntimeSecrets {
    pub fn from_env() -> Self {
        let is_production = std::env::var("POKER_ENV")
            .map(|v| v.eq_ignore_ascii_case("production"))
            .unwrap_or(false);
        let jwt_secret = std::env::var("POKER_JWT_SECRET")
            .unwrap_or_else(|_| "dev-only-insecure-poker-jwt-secret-change-in-prod-32bytes".into());
        let internal_secret = std::env::var("POKER_INTERNAL_SECRET")
            .unwrap_or_else(|_| "dev-only-insecure-internal-secret-change-in-prod".into());

        if is_production && (jwt_secret.len() < 32 || internal_secret.len() < 24) {
            panic!("FATAL: POKER_JWT_SECRET (>=32 chars) and POKER_INTERNAL_SECRET (>=24 chars) are required in production");
        }
        Self {
            jwt_secret,
            internal_secret,
            is_production,
        }
    }
}

pub fn issue_jwt(
    user_id: &str,
    username: &str,
    display_name: &str,
    is_guest: bool,
    secret: &str,
) -> Result<String, jsonwebtoken::errors::Error> {
    let now = Utc::now();
    let claims = JwtClaims {
        sub: user_id.to_string(),
        username: username.to_string(),
        display_name: display_name.to_string(),
        is_guest,
        iat: now.timestamp(),
        exp: (now + Duration::days(14)).timestamp(),
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

pub fn verify_jwt(token: &str, secret: &str) -> Option<JwtClaims> {
    let mut val = Validation::new(Algorithm::HS256);
    val.validate_exp = true;
    decode::<JwtClaims>(token, &DecodingKey::from_secret(secret.as_bytes()), &val)
        .ok()
        .map(|d| d.claims)
}

pub fn extract_token_from_headers(headers: &HeaderMap) -> Option<String> {
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        if let Some(tok) = auth.strip_prefix("Bearer ").or_else(|| auth.strip_prefix("bearer ")) {
            let t = tok.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    if let Some(cookie_hdr) = headers.get("cookie").and_then(|v| v.to_str().ok()) {
        for part in cookie_hdr.split(';') {
            let trimmed = part.trim();
            if let Some(val) = trimmed.strip_prefix(&format!("{SESSION_COOKIE_NAME}=")) {
                let v = val.trim();
                if !v.is_empty() {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

pub fn extract_claims(headers: &HeaderMap, secret: &str) -> Option<JwtClaims> {
    let tok = extract_token_from_headers(headers)?;
    verify_jwt(&tok, secret)
}

pub fn verify_internal_secret(headers: &HeaderMap, expected: &str) -> bool {
    let Some(provided) = headers
        .get("x-internal-secret")
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    constant_time_eq_str(provided, expected)
}

pub fn constant_time_eq_str(a: &str, b: &str) -> bool {
    let ha = Sha256::digest(a.as_bytes());
    let hb = Sha256::digest(b.as_bytes());
    bool::from(ha.as_slice().ct_eq(hb.as_slice()))
}

pub fn hash_pin(pin: &str, salt: &str) -> String {
    let mut h = Sha256::new();
    h.update(format!("poker-pin:{salt}:{}", pin.trim()).as_bytes());
    hex::encode(h.finalize())
}

pub fn sanitize_display_name(raw: &str, fallback: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() && *c != '<' && *c != '>')
        .collect::<String>()
        .trim()
        .chars()
        .take(24)
        .collect();
    if cleaned.is_empty() {
        fallback.to_string()
    } else {
        cleaned
    }
}

pub fn sanitize_chat_text(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_control() && *c != '<' && *c != '>')
        .collect::<String>()
        .trim()
        .chars()
        .take(240)
        .collect()
}

/// Validates an external LLM API endpoint against SSRF attacks and insecure HTTP.
pub fn validate_outbound_https_url(raw_url: &str) -> Result<url::Url, String> {
    let parsed = url::Url::parse(raw_url.trim()).map_err(|_| "URL không hợp lệ".to_string())?;
    if parsed.scheme() != "https" {
        return Err("Chỉ cho phép endpoint HTTPS để bảo vệ API Key".into());
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| "Thiếu hostname".to_string())?
        .to_lowercase();
    if host == "localhost"
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".localhost")
        || host == "metadata.google.internal"
    {
        return Err("Từ chối gọi địa chỉ nội bộ (SSRF protection)".into());
    }
    let port = parsed.port_or_known_default().unwrap_or(443);
    if let Ok(addrs) = (host.as_str(), port).to_socket_addrs() {
        for addr in addrs {
            if is_private_ip(addr.ip()) {
                return Err("Từ chối kết nối tới dải IP riêng/loopback (SSRF protection)".into());
            }
        }
    }
    Ok(parsed)
}

pub fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_unspecified()
                || v4.octets()[0] == 100 && (v4.octets()[1] & 0b1100_0000) == 64
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || (v6.segments()[0] & 0xfe00) == 0xfc00
                || (v6.segments()[0] & 0xffc0) == 0xfe80
        }
    }
}

pub fn redact_secrets(text: &str, known_secret: Option<&str>) -> String {
    let mut out = text.to_string();
    if let Some(sec) = known_secret {
        let trimmed = sec.trim();
        if trimmed.len() >= 6 {
            out = out.replace(trimmed, "[REDACTED]");
        }
    }
    for prefix in ["sk-", "AIza", "gsk_", "xai-", "Bearer "] {
        while let Some(idx) = out.find(prefix) {
            let start = if prefix == "Bearer " {
                idx + prefix.len()
            } else {
                idx
            };
            let end = out[start..]
                .find(|c: char| c.is_whitespace() || c == '&' || c == '"' || c == '\'' || c == ')')
                .map(|o| start + o)
                .unwrap_or(out.len());
            if end > start && &out[start..end] != "[REDACTED]" {
                out.replace_range(start..end, "[REDACTED]");
            } else {
                break;
            }
        }
    }
    out
}

pub fn init_tracing(service: &str) {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(format!("info,{service}=info")));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .try_init();
}

/// Built-in zero-dependency `--healthcheck` flag handler for Docker HEALTHCHECK.
pub fn maybe_run_healthcheck(default_port: u16) -> Option<i32> {
    if !std::env::args().any(|a| a == "--healthcheck") {
        return None;
    }
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default_port);
    let addr = format!("127.0.0.1:{port}");
    let Ok(mut stream) = TcpStream::connect_timeout(
        &addr.parse().unwrap(),
        StdDuration::from_secs(3),
    ) else {
        return Some(1);
    };
    let _ = stream.set_read_timeout(Some(StdDuration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(StdDuration::from_secs(3)));
    let req = format!("GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    if stream.write_all(req.as_bytes()).is_err() {
        return Some(1);
    }
    let mut buf = [0u8; 256];
    let n = stream.read(&mut buf).unwrap_or(0);
    let head = String::from_utf8_lossy(&buf[..n]);
    if head.starts_with("HTTP/1.1 200") || head.starts_with("HTTP/1.0 200") {
        Some(0)
    } else {
        Some(1)
    }
}
