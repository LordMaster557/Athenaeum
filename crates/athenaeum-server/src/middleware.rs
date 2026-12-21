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
        .map(|s| crate::krypto::mac_gleich(s.as_bytes(), token.as_bytes()))
        .unwrap_or(false);
    let query_ok = req
        .uri()
        .query()
        .unwrap_or("")
        .split('&')
        .filter_map(|paar| paar.strip_prefix("token="))
        .any(|s| crate::krypto::mac_gleich(s.as_bytes(), token.as_bytes()));
    let cookie_wert = req
        .headers()
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .map(|c| {
            c.split(';')
                .filter_map(|z| z.trim().strip_prefix("athenaeum_token="))
                .find(|v| crate::krypto::mac_gleich(v.as_bytes(), token.as_bytes()))
        });
    let cookie_ok = cookie_wert.is_some();
    let hat_cookie = cookie_wert.is_some() || req
        .headers()
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .map(|c| c.contains("athenaeum_token="))
        .unwrap_or(false);
    if !cookie_ok && !header_ok && !query_ok {
        return axum::response::IntoResponse::into_response((
            axum::http::StatusCode::UNAUTHORIZED,
            axum::Json(json!({ "fehler": "Token fehlt oder falsch" })),
        ));
    }
    let mut res = next.run(req).await;
    // Server-seitiges Set-Cookie: kommt das Token per Header oder Query und
    // liegt kein Cookie vor, setzt die Antwort eins - damit auch <img>-Tags
    // und alte UI-Sitzungen ohne eigenen Cookie-Setter authentifiziert
    // bleiben (Feedback-Review, Nachtrag 21.12.).
    if (header_ok || query_ok) && !hat_cookie {
        let wert = format!("athenaeum_token={}; path=/", token);
        if let Ok(hv) = axum::http::HeaderValue::from_str(&wert) {
            res.headers_mut().insert(axum::http::header::SET_COOKIE, hv);
        }
    }
    res
}
