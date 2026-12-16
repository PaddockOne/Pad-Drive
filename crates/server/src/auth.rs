//! In-memory sessions, backed by either PadHub or a standalone GitHub App.
mod sso;

use crate::{
    App,
    error::{Error, Result},
    now,
};
use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::Mutex, time::Duration};
use uuid::Uuid;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Actor {
    pub id: String,
    pub login: String,
}
#[derive(Clone)]
struct Session {
    actor: Actor,
    token: String, // Opaque PadHub handle in SSO mode, GitHub token otherwise.
    expires: u64,
    checked: u64,
}
struct Pending {
    verifier: String,
    expires: u64,
}
pub struct Auth {
    client: reqwest::Client,
    hub: Option<sso::Hub>,
    session_cookie: &'static str,
    login_cookie: &'static str,
    client_id: String,
    client_secret: String,
    sessions: Mutex<HashMap<String, Session>>,
    pending: Mutex<HashMap<String, Pending>>,
}
fn opaque() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}
fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn denied() -> Error {
    Error(
        StatusCode::UNAUTHORIZED,
        "authentication",
        "Connectez-vous avec GitHub.".into(),
    )
}
fn unavailable() -> Error {
    Error(
        StatusCode::BAD_GATEWAY,
        "github",
        "GitHub est temporairement indisponible.".into(),
    )
}
pub fn cookie<'a>(h: &'a HeaderMap, name: &str) -> Option<&'a str> {
    h.get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .map(str::trim)
        .find_map(|s| {
            let (k, v) = s.split_once('=')?;
            (k == name).then_some(v)
        })
}
fn initial_sessions() -> HashMap<String, Session> {
    #[cfg(test)]
    if let Ok(raw) = std::env::var("PAD_TEST_SESSION") {
        return HashMap::from([(
            hash(&raw),
            Session {
                actor: Actor {
                    id: "101".into(),
                    login: "alice".into(),
                },
                token: "test-only".into(),
                expires: now() + 28800,
                checked: u64::MAX,
            },
        )]);
    }
    HashMap::new()
}
impl Auth {
    pub fn new(origin: &str) -> std::result::Result<Self, Box<dyn std::error::Error>> {
        let hub = sso::Hub::from_env()?;
        let host_only = hub.is_some() && origin.starts_with("https://");
        Ok(Self {
            hub,
            session_cookie: if host_only {
                "__Host-paddrive-session"
            } else {
                "paddrive-session"
            },
            login_cookie: if host_only {
                "__Host-paddrive-oauth"
            } else {
                "paddrive-oauth"
            },
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .redirect(reqwest::redirect::Policy::none())
                .user_agent("PadDrive")
                .build()?,
            client_id: std::env::var("GITHUB_CLIENT_ID").unwrap_or_default(),
            client_secret: std::env::var("GITHUB_CLIENT_SECRET").unwrap_or_default(),
            sessions: Mutex::new(initial_sessions()),
            pending: Mutex::new(HashMap::new()),
        })
    }
    fn configured(&self) -> Result<()> {
        if self.hub.is_none()
            && (!self.client_id.starts_with("Iv") || self.client_secret.is_empty())
        {
            return Err(Error(
                StatusCode::SERVICE_UNAVAILABLE,
                "configuration",
                "Configurez la GitHub App sur le serveur.".into(),
            ));
        }
        Ok(())
    }
    async fn github(&self, path: &str, token: &str) -> Result<serde_json::Value> {
        let response = self
            .client
            .get(format!("https://api.github.com{path}"))
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|_| unavailable())?;
        if matches!(response.status().as_u16(), 401 | 403 | 404) {
            return Err(denied());
        }
        if !response.status().is_success() {
            return Err(unavailable());
        }
        response.json().await.map_err(|_| unavailable())
    }
    async fn access(&self, token: &str) -> Result<()> {
        let repo = self.github("/repos/PaddockOne/Paddock-one", token).await?;
        if repo["private"] != true || repo["permissions"]["pull"] != true {
            return Err(Error(
                StatusCode::FORBIDDEN,
                "access",
                "Accès au dépôt privé PaddockOne/Paddock-one requis.".into(),
            ));
        }
        Ok(())
    }
    async fn exchange(&self, origin: &str, code: &str, verifier: &str) -> Result<Session> {
        if let Some(hub) = &self.hub {
            return hub.exchange(&self.client, code, verifier).await;
        }
        let response = self
            .client
            .post("https://github.com/login/oauth/access_token")
            .header("Accept", "application/json")
            .json(&serde_json::json!({
                "client_id": self.client_id,
                "client_secret": self.client_secret,
                "code": code,
                "redirect_uri": format!("{origin}/api/auth/callback"),
                "code_verifier": verifier,
            }))
            .send()
            .await
            .map_err(|_| unavailable())?;
        if !response.status().is_success() {
            return Err(denied());
        }
        let data: serde_json::Value = response.json().await.map_err(|_| unavailable())?;
        let token = data["access_token"].as_str().ok_or_else(denied)?;
        self.access(token).await?;
        let user = self.github("/user", token).await?;
        let actor = Actor {
            id: user["id"].as_u64().ok_or_else(denied)?.to_string(),
            login: user["login"].as_str().ok_or_else(denied)?.into(),
        };
        let age = data["expires_in"].as_u64().unwrap_or(28800).min(28800);
        Ok(Session {
            actor,
            token: token.into(),
            expires: now() + age,
            checked: now(),
        })
    }

    pub async fn require(&self, headers: &HeaderMap) -> Result<Actor> {
        self.configured()?;
        let key = hash(cookie(headers, self.session_cookie).ok_or_else(denied)?);
        let session = {
            let mut sessions = self.sessions.lock().map_err(|_| Error::internal())?;
            sessions.retain(|_, s| s.expires > now());
            sessions.get(&key).cloned().ok_or_else(denied)?
        };
        // PadHub checks revocation on every call and manages its own GitHub cache.
        if self.hub.is_some() || now().saturating_sub(session.checked) >= 60 {
            let check = match &self.hub {
                Some(hub) => hub.check(&self.client, &session).await,
                None => self.access(&session.token).await,
            };
            if let Err(e) = check {
                if matches!(e.0, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) {
                    self.sessions
                        .lock()
                        .map_err(|_| Error::internal())?
                        .remove(&key);
                }
                return Err(e);
            }
            // A concurrent logout must not recreate the session.
            let mut sessions = self.sessions.lock().map_err(|_| Error::internal())?;
            let current = sessions
                .get_mut(&key)
                .filter(|s| s.expires > now())
                .ok_or_else(denied)?;
            current.checked = now();
        }
        Ok(session.actor)
    }
}
fn set_cookie(response: &mut Response, a: &App, name: &str, value: &str, age: u64) -> Result<()> {
    let secure = if a.config.origin.starts_with("https:") {
        "; Secure"
    } else {
        ""
    };
    response.headers_mut().append(
        header::SET_COOKIE,
        HeaderValue::from_str(&format!(
            "{name}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={age}{secure}"
        ))
        .map_err(|_| Error::internal())?,
    );
    Ok(())
}
#[derive(Deserialize)]
pub struct Login {
    prompt: Option<String>,
}
pub async fn login(State(a): State<App>, Query(q): Query<Login>) -> Result<Response> {
    a.auth.configured()?;
    let state = opaque();
    let verifier = opaque();
    {
        let mut pending = a.auth.pending.lock().map_err(|_| Error::internal())?;
        pending.retain(|_, p| p.expires > now());
        if pending.len() >= 1000 {
            return Err(Error(
                StatusCode::TOO_MANY_REQUESTS,
                "busy",
                "Trop de connexions en cours.".into(),
            ));
        }
        pending.insert(
            hash(&state),
            Pending {
                verifier: verifier.clone(),
                expires: now() + 600,
            },
        );
    }
    let mut url = if let Some(hub) = &a.auth.hub {
        hub.authorize(q.prompt.as_deref() == Some("none"))
    } else {
        let mut github = url::Url::parse("https://github.com/login/oauth/authorize")
            .map_err(|_| Error::internal())?;
        github.query_pairs_mut().extend_pairs([
            ("client_id", a.auth.client_id.as_str()),
            (
                "redirect_uri",
                &format!("{}/api/auth/callback", a.config.origin),
            ),
            ("code_challenge_method", "S256"),
        ]);
        github
    };
    url.query_pairs_mut().extend_pairs([
        ("state", &state),
        (
            "code_challenge",
            &URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())),
        ),
    ]);
    let mut response = Redirect::to(url.as_str()).into_response();
    set_cookie(&mut response, &a, a.auth.login_cookie, &state, 600)?;
    Ok(response)
}
#[derive(Deserialize)]
pub struct Callback {
    state: Option<String>,
    code: Option<String>,
    error: Option<String>,
}
pub async fn callback(
    State(a): State<App>,
    headers: HeaderMap,
    Query(q): Query<Callback>,
) -> Result<Response> {
    a.auth.configured()?;
    let result = async {
        let state = cookie(&headers, a.auth.login_cookie).ok_or_else(denied)?;
        if q.state.as_deref() != Some(state) {
            return Err(denied());
        }
        let flow = a
            .auth
            .pending
            .lock()
            .map_err(|_| Error::internal())?
            .remove(&hash(state))
            .filter(|p| p.expires > now())
            .ok_or_else(denied)?;
        if a.auth.hub.is_some() && q.error.as_deref() == Some("login_required") {
            return Ok(None);
        }
        if q.error.is_some() {
            return Err(denied());
        }
        let code = q
            .code
            .as_deref()
            .filter(|v| !v.is_empty())
            .ok_or_else(denied)?;
        let session = a
            .auth
            .exchange(&a.config.origin, code, &flow.verifier)
            .await?;
        let age = session.expires.saturating_sub(now());
        if age == 0 {
            return Err(denied());
        }
        let raw = opaque();
        let mut sessions = a.auth.sessions.lock().map_err(|_| Error::internal())?;
        sessions.retain(|_, s| s.expires > now());
        if sessions.len() >= 10000 {
            return Err(Error::internal());
        }
        if let Some(old) = cookie(&headers, a.auth.session_cookie) {
            sessions.remove(&hash(old));
        }
        sessions.insert(hash(&raw), session);
        Ok(Some((raw, age)))
    }
    .await;
    let target = match &result {
        Ok(Some(_)) if a.auth.hub.is_some() => "/?auth=connected",
        Ok(Some(_)) => "/",
        Ok(None) => "/?auth=login_required",
        Err(e) if e.0 == StatusCode::SERVICE_UNAVAILABLE => "/?auth=unavailable",
        Err(_) => "/?auth=denied",
    };
    let mut response = Redirect::to(target).into_response();
    set_cookie(&mut response, &a, a.auth.login_cookie, "", 0)?;
    if let Ok(Some((raw, age))) = result {
        set_cookie(&mut response, &a, a.auth.session_cookie, &raw, age)?;
    }
    Ok(response)
}
pub async fn me(State(a): State<App>, headers: HeaderMap) -> Response {
    let mut response = a.auth.require(&headers).await.map(Json).into_response();
    if a.auth.hub.is_some() {
        response
            .headers_mut()
            .insert("x-pad-sso", HeaderValue::from_static("1"));
    }
    response
}
pub async fn logout(State(a): State<App>, headers: HeaderMap) -> Result<Response> {
    let key = cookie(&headers, a.auth.session_cookie).map(hash);
    if let Some(hub) = &a.auth.hub {
        let session = a
            .auth
            .sessions
            .lock()
            .map_err(|_| Error::internal())?
            .get(key.as_ref().ok_or_else(denied)?)
            .cloned()
            .ok_or_else(denied)?;
        // Keep the handle for a retry if PadHub cannot confirm global sign-out.
        hub.logout(&a.auth.client, &session.token).await?;
    }
    if let Some(key) = key {
        a.auth
            .sessions
            .lock()
            .map_err(|_| Error::internal())?
            .remove(&key);
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    set_cookie(&mut response, &a, a.auth.session_cookie, "", 0)?;
    Ok(response)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Only launched by tests/integration.py with temporary SFTP configuration"]
    fn fixture_server() {
        crate::main().unwrap();
    }
    #[tokio::test]
    async fn sessions_reject_missing_unknown_and_expired_cookies() {
        let mut auth = Auth::new("http://127.0.0.1").unwrap();
        auth.hub = None;
        auth.client_id = "Iv-test".into();
        auth.client_secret = "test-only".into();
        let mut headers = HeaderMap::new();
        assert_eq!(
            auth.require(&headers).await.unwrap_err().0,
            StatusCode::UNAUTHORIZED
        );
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("paddrive-session=unknown"),
        );
        assert_eq!(
            auth.require(&headers).await.unwrap_err().0,
            StatusCode::UNAUTHORIZED
        );
        let session = Session {
            actor: Actor {
                id: "1".into(),
                login: "alice".into(),
            },
            token: "never-sent".into(),
            expires: now() + 60,
            checked: now(),
        };
        auth.sessions
            .lock()
            .unwrap()
            .insert(hash("known"), session.clone());
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("paddrive-session=known"),
        );
        assert_eq!(auth.require(&headers).await.unwrap().login, "alice");
        auth.sessions.lock().unwrap().insert(
            hash("known"),
            Session {
                expires: now() - 1,
                ..session
            },
        );
        assert_eq!(
            auth.require(&headers).await.unwrap_err().0,
            StatusCode::UNAUTHORIZED
        );
        assert!(auth.sessions.lock().unwrap().is_empty());
    }
    #[test]
    fn cookies_are_exact() {
        let mut h = HeaderMap::new();
        h.insert(
            header::COOKIE,
            HeaderValue::from_static("other=x; paddrive-session=abc"),
        );
        assert_eq!(cookie(&h, "paddrive-session"), Some("abc"));
        assert_eq!(cookie(&h, "session"), None);
    }
    #[test]
    fn tokens_are_random_and_hashes_are_one_way() {
        let a = opaque();
        assert_ne!(a, opaque());
        assert_eq!(a.len(), 64);
        assert_ne!(hash(&a), a);
    }
}
