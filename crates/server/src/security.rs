use crate::{App, error::Error};
use axum::{
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
pub async fn guard(State(app): State<App>, mut req: Request, next: Next) -> Response {
    let h = req.headers();
    let host = h.get(header::HOST).and_then(|v| v.to_str().ok());
    if host != Some(app.config.authority.as_str()) {
        return Error(
            StatusCode::FORBIDDEN,
            "host",
            "Hôte HTTP non autorisé".into(),
        )
        .into_response();
    }
    let origin = h.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    let write = !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    // The browser submits the archive selection as a native download form.
    let archive_form = req.method() == Method::POST && req.uri().path() == crate::archive::ROUTE;
    let navigation = !write
        && h.get("sec-fetch-mode").is_some_and(|s| s == "navigate")
        && (req.uri().path() == "/api/auth/callback" || !req.uri().path().starts_with("/api/"));
    if !navigation
        && (origin.is_some_and(|s| s != app.config.origin)
            || h.get("sec-fetch-site").is_some_and(|s| s == "cross-site")
            || (write
                && (origin != Some(app.config.origin.as_str())
                    || (!archive_form
                        && h.get("x-glassftp").and_then(|v| v.to_str().ok()) != Some("1")))))
    {
        return Error(
            StatusCode::FORBIDDEN,
            "origin",
            "Origine de la requête non autorisée".into(),
        )
        .into_response();
    }
    if req.uri().path().starts_with("/api/v1/") {
        match app.auth.require(req.headers()).await {
            Ok(actor) => {
                req.extensions_mut().insert(actor);
            }
            Err(error) => return error.into_response(),
        }
    }
    let mut response = next.run(req).await;
    let h = response.headers_mut();
    let csp = if archive_form {
        // The archive response must be allowed in PadDrive's download iframe.
        "default-src 'none'; frame-ancestors 'self'"
    } else {
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' blob:; media-src 'self' blob:; connect-src 'self'; object-src 'none'; frame-src 'self' blob:; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"
    };
    h.entry(header::CONTENT_SECURITY_POLICY)
        .or_insert(HeaderValue::from_static(csp));
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
