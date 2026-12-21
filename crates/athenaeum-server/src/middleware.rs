// Middleware (Feedback-Paket 4: ausgegliedert): CSP-Header fuer alle Antworten
// und Token-Pruefung fuer alle /api-Endpunkte (Feedback-Review 21.12.).
use super::Geteilter;
use serde_json::json;

pub async fn add_csp(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let mut res = next.run(req).await;
    res.headers_mut().insert(
        axum::http::header::CONTENT_SECURITY_POLICY,
        axum::http::HeaderValue::from_static(
            // frame-ancestors laesst die eigene App (Tauri-WebView) fram'en -
            // die UI lebt per iframe in der App; alles andere bleibt draussen.
            "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; object-src 'none'; frame-ancestors 'self' http://tauri.localhost tauri://localhost; base-uri 'self'",
        ),
    );
    res
}

/// Token-Pruefung fuer alle /api-Endpunkte (Feedback-Paket 1): Shared Secret
/// aus der Config; leer laesst die Auth aus (Entwicklung). Der Token reist
/// als Header `X-Athenaeum-Token` oder als `?token=`; /api/health bleibt für
/// Monitoring frei.
pub async fn auth_check(
    axum::extract::State(zustand): axum::extract::State<Geteilter>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let token = zustand.konfig.api_token.clone();
    if token.is_empty() {
        return next.run(req).await;
    }
    let pfad = req.uri().path().to_string();
    if !pfad.starts_with("/api/") || pfad == "/api/health" {
        return next.run(req).await;
    }
    let header_ok = req
        .headers()
        .get("x-athenaeum-token")
        .and_then(|v| v.to_str().ok())
        .map(|s| s == token)
        .unwrap_or(false);
    let query_ok = req
        .uri()
        .query()
        .unwrap_or("")
        .split('&')
        .filter_map(|paar| paar.strip_prefix("token="))
        .any(|s| s == token);
    if header_ok || query_ok {
        next.run(req).await
    } else {
        axum::response::IntoResponse::into_response((
            axum::http::StatusCode::UNAUTHORIZED,
            axum::Json(json!({ "fehler": "Token fehlt oder falsch" })),
        ))
    }
}


// ---------------------------------------------------------------------------
// Verknuepfungen Dokument <-> Dokument (Roadmap D): eine Kante gilt in
// beide Richtungen; die Detail-Ansicht pflegt sie, der Index bleibt ruhig.
// ---------------------------------------------------------------------------
