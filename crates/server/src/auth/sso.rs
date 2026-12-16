//! Optional PadHub client. The browser never receives a handle or client secret.
use super::{Actor, Session, denied};
use crate::{
    error::{Error, Result},
    now,
};
use axum::http::StatusCode;
use reqwest::{Client, Response};
use serde::Deserialize;
use serde_json::{Value, json};
use url::Url;

pub(super) struct Hub {
    public: Url,
    internal: String,
    secret: String,
}

fn unavailable() -> Error {
    Error(
        StatusCode::SERVICE_UNAVAILABLE,
        "sso",
        "Connexion à PadHub indisponible. Réessayez dans un instant.".into(),
    )
}

fn origin(raw: &str) -> std::result::Result<Url, &'static str> {
    let invalid = "Origine PadHub invalide. HTTPS requis hors développement loopback.";
    let url = Url::parse(raw).map_err(|_| invalid)?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if !(url.scheme() == "https" || url.scheme() == "http" && local)
        || url.origin().ascii_serialization() != raw.strip_suffix('/').unwrap_or(raw)
    {
        return Err(invalid);
    }
    Ok(url)
}

fn base64_url(value: &str) -> bool {
    value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

#[derive(Deserialize)]
struct Identity {
    user: Actor,
    #[serde(rename = "expiresAt")]
    expires_at: u64,
    handle: Option<String>,
}

impl Identity {
    fn expires(&self) -> Result<u64> {
        if self.user.id.parse::<u64>().unwrap_or_default() == 0 || self.user.login.trim().is_empty()
        {
            return Err(unavailable());
        }
        let expires = self.expires_at / 1000;
        if expires <= now() {
            return Err(denied());
        }
        Ok(expires.min(now() + 28800))
    }
}

impl Hub {
    pub(super) fn from_env() -> std::result::Result<Option<Self>, &'static str> {
        fn setting(name: &str) -> std::result::Result<String, &'static str> {
            match std::env::var(name) {
                Ok(value) => Ok(value),
                Err(std::env::VarError::NotPresent) => Ok(String::new()),
                Err(_) => Err("Valeur de configuration PadHub invalide."),
            }
        }
        Self::configure(
            &setting("PAD_SSO_URL")?,
            &setting("PAD_SSO_INTERNAL_URL")?,
            setting("PAD_SSO_SECRET")?,
        )
    }

    fn configure(
        public: &str,
        internal: &str,
        secret: String,
    ) -> std::result::Result<Option<Self>, &'static str> {
        if public.is_empty() && internal.is_empty() && secret.is_empty() {
            return Ok(None);
        }
        if public.is_empty() || !(32..=128).contains(&secret.len()) || !base64_url(&secret) {
            return Err(
                "Configurez PAD_SSO_URL et PAD_SSO_SECRET (32 à 128 caractères base64url) ensemble.",
            );
        }
        let internal = origin(if internal.is_empty() {
            public
        } else {
            internal
        })?;
        Ok(Some(Self {
            public: origin(public)?,
            internal: internal.origin().ascii_serialization(),
            secret,
        }))
    }

    pub(super) fn authorize(&self, silent: bool) -> Url {
        let mut url = self.public.clone();
        url.set_path("/api/sso/authorize");
        url.query_pairs_mut().extend_pairs([
            ("client", "drive"),
            ("prompt", if silent { "none" } else { "login" }),
        ]);
        url
    }

    async fn post(&self, client: &Client, method: &str, body: Value) -> Result<Response> {
        let response = client
            .post(format!("{}/api/sso/{method}", self.internal))
            .bearer_auth(&self.secret)
            .json(&body)
            .send()
            .await
            .map_err(|_| unavailable())?;
        match response.status() {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(denied()),
            StatusCode::OK if method != "logout" => Ok(response),
            StatusCode::NO_CONTENT if method == "logout" => Ok(response),
            _ => Err(unavailable()),
        }
    }

    pub(super) async fn exchange(
        &self,
        client: &Client,
        code: &str,
        verifier: &str,
    ) -> Result<Session> {
        let body = json!({"client":"drive", "code":code, "code_verifier":verifier});
        let grant: Identity = self
            .post(client, "exchange", body)
            .await?
            .json()
            .await
            .map_err(|_| unavailable())?;
        let expires = grant.expires()?;
        let handle = grant
            .handle
            .filter(|v| v.len() == 43 && base64_url(v))
            .ok_or_else(unavailable)?;
        Ok(Session {
            actor: grant.user,
            token: handle,
            expires,
            checked: now(),
        })
    }

    pub(super) async fn check(&self, client: &Client, session: &Session) -> Result<()> {
        let body = json!({"client":"drive", "handle":session.token});
        let identity: Identity = self
            .post(client, "check", body)
            .await?
            .json()
            .await
            .map_err(|_| unavailable())?;
        identity.expires()?;
        if identity.user.id != session.actor.id {
            return Err(denied());
        }
        Ok(())
    }

    pub(super) async fn logout(&self, client: &Client, handle: &str) -> Result<()> {
        self.post(client, "logout", json!({"client":"drive", "handle":handle}))
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuration_requires_both_settings_and_safe_origins() {
        let public = "https://hub.example.org";
        let local = "http://127.0.0.1:4100";
        let secret = "a".repeat(32);
        assert!(Hub::configure("", "", String::new()).unwrap().is_none());
        assert!(Hub::configure(public, "", String::new()).is_err());
        assert!(Hub::configure("", local, secret.clone()).is_err());
        for invalid in ["s".repeat(31), "s".repeat(129), "!".repeat(32)] {
            assert!(Hub::configure(public, "", invalid).is_err());
        }
        for invalid in [
            "http://hub.example.org",
            "https://name@hub.example.org",
            "https://hub.example.org/other",
            "https://hub.example.org?query",
            "https://hub.example.org#anchor",
            "file:///tmp",
            "http://localhost.example.org",
        ] {
            assert!(Hub::configure(invalid, "", secret.clone()).is_err());
            assert!(Hub::configure(public, invalid, secret.clone()).is_err());
        }
        let hub = Hub::configure(public, local, secret).unwrap().unwrap();
        assert_eq!(hub.internal, local);
        assert_eq!(
            hub.authorize(true).as_str(),
            "https://hub.example.org/api/sso/authorize?client=drive&prompt=none"
        );
        assert!(hub.authorize(false).as_str().ends_with("prompt=login"));
    }

    #[test]
    fn malformed_and_expired_identity_rejected_and_lifetime_capped() {
        let mut identity = Identity {
            user: Actor {
                id: "123".into(),
                login: "alice".into(),
            },
            expires_at: now() * 1000,
            handle: None,
        };
        assert_eq!(identity.expires().unwrap_err().0, StatusCode::UNAUTHORIZED);
        identity.expires_at = (now() + 50_000) * 1000;
        assert!(identity.expires().unwrap() <= now() + 28800);
        identity.user.id = "invalid".into();
        assert!(identity.expires().is_err());
    }
}
