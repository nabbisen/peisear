use std::time::Instant;

use peisear_auth::jwt;
use peisear_core::notifications::Severity;
use peisear_storage::subjects::SubjectId;

use super::*;
use crate::config::TlsMode;

const TEST_JWT_SECRET: &str = "test-jwt-secret-must-not-be-used-in-production";

fn test_subject_id(user_id: &str) -> SubjectId {
    let token = jwt::issue(user_id, "unused@example.test", 0, TEST_JWT_SECRET).unwrap();
    let (rid, _) = jwt::verify(&token, TEST_JWT_SECRET).unwrap();
    SubjectId::from(&rid)
}

fn make_event() -> DispatchEvent {
    DispatchEvent {
        user_id: test_subject_id("u"),
        kind: "burnout_overload".to_string(),
        severity: Severity::Watch,
        title: "t".to_string(),
        body: "b".to_string(),
        payload_json: None,
    }
}

/// `RFC 039`: before this bound existed, this exact shape — a
/// listener that accepts the TCP connection and never replies —
/// hung for at least 90 seconds with no error (measured by hand
/// while diagnosing `024-a-send-that-never-returns.md`, the finding
/// that became this RFC). The send must now fail well inside a bound
/// far short of that, proving the timeout actually applies to the
/// whole `connect, login, send, quit` sequence rather than some
/// prefix of it.
#[tokio::test]
async fn email_send_against_a_silent_listener_fails_within_the_bound() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("local_addr");
    let _accept_loop = tokio::spawn(async move {
        // Accept and hold every connection; never read or write.
        // Dropped with the task when the test's own runtime shuts
        // down at the end of the function.
        let mut held = Vec::new();
        while let Ok((socket, _)) = listener.accept().await {
            held.push(socket);
        }
    });

    // `Starttls`, not `Implicit`: a plaintext `TokioPlainTransport::connect`
    // never touches rustls until the protocol actually negotiates the
    // upgrade (`wasm-smtp-tokio`'s own transport.rs), and our listener
    // never writes the initial greeting line that negotiation needs — so
    // the hang this test exercises happens entirely in the plaintext
    // read, the same "whole send never returns" shape `Implicit`'s
    // immediate TLS handshake would hang in. `RFC 040` has since pinned
    // this workspace to one rustls crypto-provider backend, so `Implicit`
    // would no longer panic here either (see
    // `implicit_tls_against_an_accepting_listener_returns_an_error_not_a_panic`
    // below) — `Starttls` is kept here because it is still the cleaner
    // reproduction of *this* test's own subject, the unbounded hang.
    let cfg = SmtpConfig {
        host: "127.0.0.1".to_string(),
        port: addr.port(),
        tls_mode: TlsMode::Starttls,
        username: "test@example.com".to_string(),
        password: "x".to_string(),
        from_address: "test@example.com".to_string(),
        from_name: None,
    };
    let event = make_event();

    let started = Instant::now();
    let result = send_via_channel(
        peisear_core::notifications::channel::EMAIL,
        &event,
        Some(&cfg),
        Some("to@example.test"),
    )
    .await;
    let elapsed = started.elapsed();

    assert!(
        result.is_err(),
        "a listener that never replies must not be reported as a successful send"
    );
    assert!(
        elapsed < EMAIL_SEND_TIMEOUT + std::time::Duration::from_secs(10),
        "send_via_channel took {elapsed:?}; the bound is {EMAIL_SEND_TIMEOUT:?} \
         plus generous CI slack — it must not hang indefinitely"
    );
}

/// `RFC 040` / `ISSUE-009`: before this workspace linked exactly one
/// rustls crypto-provider backend, `TlsMode::Implicit`'s immediate TLS
/// handshake panicked against *any* listener, including one that
/// merely accepts the TCP connection and never replies — `rustls`
/// refused to guess between the two backend features Cargo had
/// unified onto one build. The send must now fail cleanly (bounded by
/// `RFC 039`'s own timeout, since a real handshake against a listener
/// that never sends a byte simply never completes) rather than
/// panicking and taking `dispatch_loop` down with it.
#[tokio::test]
async fn implicit_tls_against_an_accepting_listener_returns_an_error_not_a_panic() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("local_addr");
    let _accept_loop = tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((socket, _)) = listener.accept().await {
            held.push(socket);
        }
    });

    let cfg = SmtpConfig {
        host: "127.0.0.1".to_string(),
        port: addr.port(),
        tls_mode: TlsMode::Implicit,
        username: "test@example.com".to_string(),
        password: "x".to_string(),
        from_address: "test@example.com".to_string(),
        from_name: None,
    };
    let event = make_event();

    let started = Instant::now();
    let result = send_via_channel(
        peisear_core::notifications::channel::EMAIL,
        &event,
        Some(&cfg),
        Some("to@example.test"),
    )
    .await;
    let elapsed = started.elapsed();

    assert!(
        result.is_err(),
        "an implicit-TLS handshake against a listener that never replies \
         must fail cleanly, not succeed"
    );
    assert!(
        elapsed < EMAIL_SEND_TIMEOUT + std::time::Duration::from_secs(10),
        "send_via_channel took {elapsed:?}; the bound is {EMAIL_SEND_TIMEOUT:?} \
         plus generous CI slack — it must not hang indefinitely"
    );
}

/// `ROW-001` round 2: `is_network` classifies today's three channel
/// ids correctly. Not exhaustive over a type (these are `&str`
/// constants, not an enum — the same reason
/// `peisear-core::notifications::enumeration_guard` exists one crate
/// over), so this is a tripwire on the three known values, not a
/// proof the function can never be wrong about a fourth.
#[test]
fn is_network_classifies_the_three_known_channels() {
    use peisear_core::notifications::channel;

    assert!(is_network(channel::EMAIL), "email is the network channel");
    assert!(!is_network(channel::IN_APP), "in_app is a local no-op");
    assert!(!is_network(channel::WEBHOOK), "webhook is still a log stub");
}
