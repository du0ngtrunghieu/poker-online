use service_common::{
    constant_time_eq_str, hash_pin, issue_jwt, redact_secrets, sanitize_chat_text,
    sanitize_display_name, validate_outbound_https_url, verify_jwt,
};

#[test]
fn jwt_issue_and_verify_roundtrip() {
    let secret = "super-secure-test-secret-key-at-least-32-bytes";
    let tok = issue_jwt("u-1", "alice", "Alice", false, secret).unwrap();
    let claims = verify_jwt(&tok, secret).expect("valid token");
    assert_eq!(claims.sub, "u-1");
    assert_eq!(claims.username, "alice");
    assert!(!claims.is_guest);
    assert!(verify_jwt(&tok, "wrong-secret-key-at-least-32-bytes").is_none());
}

#[test]
fn ssrf_and_insecure_http_protection() {
    assert!(validate_outbound_https_url("http://api.openai.com/v1/chat/completions").is_err());
    assert!(validate_outbound_https_url("https://localhost/v1/chat").is_err());
    assert!(validate_outbound_https_url("https://127.0.0.1/v1/chat").is_err());
    assert!(validate_outbound_https_url("https://169.254.169.254/latest/meta-data").is_err());
    assert!(validate_outbound_https_url("https://10.0.0.5/internal").is_err());
    assert!(validate_outbound_https_url("https://192.168.1.1/router").is_err());
    assert!(validate_outbound_https_url("https://metadata.google.internal/v1").is_err());
    assert!(validate_outbound_https_url("https://api.groq.com/openai/v1/chat/completions").is_ok());
}

#[test]
fn secret_redaction_and_pin_hashing_and_sanitization() {
    let fake_key = ["sk", "-secret1234567890abcdef"].concat();
    let fake_aiza = ["AIza", "SyFakeKey0987654321"].concat();
    let msg = format!("Failed Bearer {fake_key} and ?key={fake_aiza}");
    let clean = redact_secrets(&msg, Some("custom-token-999"));
    assert!(!clean.contains(&fake_key));
    assert!(!clean.contains(&fake_aiza));
    assert!(clean.contains("[REDACTED]"));

    let h1 = hash_pin("4242", "ROOM01");
    let h2 = hash_pin("4242", "ROOM01");
    let h3 = hash_pin("4242", "ROOM02");
    assert!(constant_time_eq_str(&h1, &h2));
    assert!(!constant_time_eq_str(&h1, &h3));

    assert_eq!(sanitize_display_name("<script>Hi</script>\n", "Guest"), "scriptHi/script");
    assert_eq!(sanitize_chat_text("  hello <b>world</b> \x07 "), "hello bworld/b");
}
