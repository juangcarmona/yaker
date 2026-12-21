//! Bearer-token verification and the mapping from clients to consumers and domain grants.

use std::{
    collections::{HashMap, HashSet},
    path::Path,
    time::{Duration, Instant},
};

use axum::http::{HeaderMap, header::AUTHORIZATION};
use jsonwebtoken::{
    Algorithm, DecodingKey, Validation, decode, decode_header,
    jwk::{Jwk, JwkSet},
};
use serde::Deserialize;
use tokio::sync::RwLock;

use crate::{
    config::{AuthConfig, KeySource},
    error::ApiError,
    source::valid_name,
};

const ALLOWED_ALGORITHMS: [Algorithm; 9] = [
    Algorithm::RS256,
    Algorithm::RS384,
    Algorithm::RS512,
    Algorithm::PS256,
    Algorithm::PS384,
    Algorithm::PS512,
    Algorithm::ES256,
    Algorithm::ES384,
    Algorithm::EdDSA,
];
const LEEWAY_SECONDS: u64 = 30;
const MIN_REFRESH_GAP: Duration = Duration::from_secs(30);
const MAX_KEY_AGE: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Read,
    SearchRestricted,
    Write,
}

impl Action {
    fn verb(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::SearchRestricted => "search restricted",
            Self::Write => "write",
        }
    }
}

/// The authenticated client and the consumer it acts for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    pub client: String,
    pub consumer: String,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Permissions {
    read: bool,
    assert_source_scope: bool,
    write: bool,
}

#[derive(Debug, Clone)]
struct ClientGrants {
    consumer: String,
    domains: HashMap<String, Permissions>,
}

/// Which consumer each client acts for and which domains it may read or write.
#[derive(Debug, Clone, Default)]
pub struct Grants {
    clients: HashMap<String, ClientGrants>,
    restricted: HashMap<String, HashSet<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GrantsFile {
    #[serde(default)]
    clients: Vec<ClientEntry>,
    #[serde(default)]
    restricted_collections: Vec<CollectionEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CollectionEntry {
    consumer: String,
    domain: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClientEntry {
    id: String,
    consumer: String,
    #[serde(default)]
    grants: Vec<GrantEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GrantEntry {
    domain: String,
    actions: Vec<String>,
}

impl Grants {
    pub(crate) fn has_restricted_collections(&self) -> bool {
        !self.restricted.is_empty()
    }

    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("cannot read grants file {}: {e}", path.display()))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> anyhow::Result<Self> {
        let file: GrantsFile =
            toml::from_str(text).map_err(|e| anyhow::anyhow!("grants file is invalid: {e}"))?;
        let mut restricted: HashMap<String, HashSet<String>> = HashMap::new();
        for collection in file.restricted_collections {
            anyhow::ensure!(
                valid_name(&collection.consumer) && valid_name(&collection.domain),
                "restricted collection has an invalid consumer or domain"
            );
            anyhow::ensure!(
                restricted
                    .entry(collection.consumer)
                    .or_default()
                    .insert(collection.domain),
                "restricted collection appears twice"
            );
        }
        let mut clients = HashMap::new();
        for entry in file.clients {
            let id = entry.id.trim().to_string();
            anyhow::ensure!(!id.is_empty(), "grants file has a client without an id");
            anyhow::ensure!(
                valid_name(&entry.consumer),
                "client {id} has an invalid consumer name {:?}",
                entry.consumer
            );
            let mut domains: HashMap<String, Permissions> = HashMap::new();
            for grant in entry.grants {
                anyhow::ensure!(
                    valid_name(&grant.domain),
                    "client {id} has an invalid domain name {:?}",
                    grant.domain
                );
                let permissions = domains.entry(grant.domain).or_default();
                for action in grant.actions {
                    match action.as_str() {
                        "read" => permissions.read = true,
                        "assert-source-scope" => permissions.assert_source_scope = true,
                        "write" => permissions.write = true,
                        other => anyhow::bail!("client {id} grants an unknown action {other:?}"),
                    }
                }
            }
            for (domain, permissions) in &domains {
                anyhow::ensure!(
                    !permissions.assert_source_scope
                        || (permissions.read
                            && restricted
                                .get(&entry.consumer)
                                .is_some_and(|domains| domains.contains(domain))),
                    "client {id} needs read access to a restricted collection to assert source scope"
                );
            }
            let previous = clients.insert(
                id.clone(),
                ClientGrants {
                    consumer: entry.consumer,
                    domains,
                },
            );
            anyhow::ensure!(
                previous.is_none(),
                "client {id} appears twice in the grants file"
            );
        }
        Ok(Self {
            clients,
            restricted,
        })
    }

    fn check(&self, client: &str, domain: &str, action: Action) -> Result<Caller, ApiError> {
        let forbidden = || {
            ApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "forbidden",
                format!("This client may not {} domain {domain}.", action.verb()),
            )
        };
        let grants = self.clients.get(client).ok_or_else(forbidden)?;
        let permissions = grants.domains.get(domain).copied().unwrap_or_default();
        let restricted = self
            .restricted
            .get(&grants.consumer)
            .is_some_and(|domains| domains.contains(domain));
        let allowed = match action {
            Action::Read => permissions.read && !restricted,
            Action::SearchRestricted => {
                restricted && permissions.read && permissions.assert_source_scope
            }
            Action::Write => permissions.write,
        };
        if !allowed {
            return Err(forbidden());
        }
        Ok(Caller {
            client: client.to_string(),
            consumer: grants.consumer.clone(),
        })
    }
}

struct KeyState {
    set: JwkSet,
    fetched_at: Option<Instant>,
    attempted_at: Option<Instant>,
}

/// Signing keys from a file read at startup or from a JWKS URL refreshed on demand.
pub struct Keys {
    source: Option<KeySource>,
    http: reqwest::Client,
    state: RwLock<KeyState>,
}

impl Keys {
    pub async fn load(source: KeySource) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;
        let keys = Self {
            source: Some(source.clone()),
            http,
            state: RwLock::new(KeyState {
                set: JwkSet { keys: Vec::new() },
                fetched_at: None,
                attempted_at: None,
            }),
        };
        match &source {
            KeySource::File(path) => {
                let text = std::fs::read_to_string(path)
                    .map_err(|e| anyhow::anyhow!("cannot read key file {}: {e}", path.display()))?;
                let set: JwkSet = serde_json::from_str(&text)
                    .map_err(|e| anyhow::anyhow!("key file is not a JWKS document: {e}"))?;
                keys.state.write().await.set = set;
            }
            KeySource::Url(_) => {
                if let Err(err) = keys.refresh().await {
                    tracing::warn!(error = %err, "signing keys are not available yet");
                }
            }
        }
        Ok(keys)
    }

    /// Fixed keys that are never refreshed.
    pub fn fixed(set: JwkSet) -> Self {
        Self {
            source: None,
            http: reqwest::Client::new(),
            state: RwLock::new(KeyState {
                set,
                fetched_at: None,
                attempted_at: None,
            }),
        }
    }

    async fn refresh(&self) -> anyhow::Result<()> {
        let Some(KeySource::Url(url)) = &self.source else {
            return Ok(());
        };
        let mut state = self.state.write().await;
        if state
            .attempted_at
            .is_some_and(|at| at.elapsed() < MIN_REFRESH_GAP)
        {
            return Ok(());
        }
        state.attempted_at = Some(Instant::now());
        let set: JwkSet = self
            .http
            .get(url.clone())
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        state.set = set;
        state.fetched_at = Some(Instant::now());
        Ok(())
    }

    async fn find(&self, kid: &str) -> Result<Jwk, ApiError> {
        let is_url = matches!(self.source, Some(KeySource::Url(_)));
        if is_url {
            let stale = {
                let state = self.state.read().await;
                state.fetched_at.is_none_or(|at| at.elapsed() > MAX_KEY_AGE)
                    || state.set.find(kid).is_none()
            };
            if stale && let Err(err) = self.refresh().await {
                tracing::warn!(error = %err, "signing key refresh failed");
            }
        }
        let state = self.state.read().await;
        if let Some(jwk) = state.set.find(kid) {
            return Ok(jwk.clone());
        }
        if is_url && state.fetched_at.is_none() {
            return Err(ApiError::unavailable(
                "identity_unavailable",
                "YAKER cannot obtain the signing keys of its identity provider. Retry later.",
            ));
        }
        Err(invalid_token())
    }
}

fn invalid_token() -> ApiError {
    ApiError::new(
        axum::http::StatusCode::UNAUTHORIZED,
        "invalid_token",
        "The access token is not valid for YAKER.",
    )
}

pub struct Authenticator {
    issuer: String,
    audience: String,
    client_claim: String,
    keys: Keys,
    grants: Grants,
}

impl Authenticator {
    pub fn new(cfg: &AuthConfig, keys: Keys, grants: Grants) -> Self {
        Self {
            issuer: cfg.issuer.clone(),
            audience: cfg.audience.clone(),
            client_claim: cfg.client_claim.clone(),
            keys,
            grants,
        }
    }

    /// Verifies the bearer token and checks that its client may act on the domain.
    pub async fn authorize(
        &self,
        headers: &HeaderMap,
        domain: &str,
        action: Action,
    ) -> Result<Caller, ApiError> {
        let client = self.authenticate(headers).await?;
        self.grants.check(&client, domain, action)
    }

    async fn authenticate(&self, headers: &HeaderMap) -> Result<String, ApiError> {
        let token = headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| {
                let (scheme, token) = v.split_once(' ')?;
                scheme.eq_ignore_ascii_case("bearer").then(|| token.trim())
            })
            .filter(|t| !t.is_empty())
            .ok_or_else(|| {
                ApiError::new(
                    axum::http::StatusCode::UNAUTHORIZED,
                    "unauthenticated",
                    "Send an access token as a bearer token.",
                )
            })?;

        let header = decode_header(token).map_err(|_| invalid_token())?;
        if !ALLOWED_ALGORITHMS.contains(&header.alg) {
            return Err(invalid_token());
        }
        let kid = header.kid.as_deref().ok_or_else(invalid_token)?;
        let jwk = self.keys.find(kid).await?;
        if let Some(key_alg) = jwk.common.key_algorithm {
            let same = serde_json::to_value(key_alg).ok() == serde_json::to_value(header.alg).ok();
            if !same {
                return Err(invalid_token());
            }
        }
        let key = DecodingKey::from_jwk(&jwk).map_err(|_| invalid_token())?;

        let mut validation = Validation::new(header.alg);
        validation.set_issuer(&[&self.issuer]);
        validation.set_audience(&[&self.audience]);
        validation.set_required_spec_claims(&["exp", "iss", "aud"]);
        validation.validate_nbf = true;
        validation.leeway = LEEWAY_SECONDS;

        let claims = decode::<serde_json::Value>(token, &key, &validation)
            .map_err(|_| invalid_token())?
            .claims;
        match claims.get(&self.client_claim) {
            Some(serde_json::Value::String(s)) if !s.is_empty() => Ok(s.clone()),
            _ => Err(invalid_token()),
        }
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use jsonwebtoken::{EncodingKey, Header, encode, jwk::JwkSet};
    use ring::signature::{Ed25519KeyPair, KeyPair};

    /// An Ed25519 signer and the JWKS document that verifies it.
    pub struct Signer {
        key: EncodingKey,
        pub kid: String,
        pub jwks: JwkSet,
    }

    impl Signer {
        pub fn new(kid: &str) -> Self {
            let rng = ring::rand::SystemRandom::new();
            let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
            let pair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
            let x = URL_SAFE_NO_PAD.encode(pair.public_key().as_ref());
            let jwks = serde_json::from_value(serde_json::json!({
                "keys": [{ "kty": "OKP", "crv": "Ed25519", "x": x, "kid": kid, "alg": "EdDSA", "use": "sig" }]
            }))
            .unwrap();
            Self {
                key: EncodingKey::from_ed_der(pkcs8.as_ref()),
                kid: kid.to_string(),
                jwks,
            }
        }

        pub fn token(&self, claims: serde_json::Value) -> String {
            let mut header = Header::new(jsonwebtoken::Algorithm::EdDSA);
            header.kid = Some(self.kid.clone());
            encode(&header, &claims, &self.key).unwrap()
        }
    }

    pub fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use axum::http::{HeaderValue, StatusCode};
    use serde_json::json;

    use super::{testing::*, *};

    const GRANTS: &str = r#"
[[clients]]
id = "support-app"
consumer = "support"

[[clients.grants]]
domain = "handbook"
actions = ["read", "write"]

[[clients.grants]]
domain = "archive"
actions = ["write"]
"#;

    fn authenticator(signer: &Signer) -> Authenticator {
        let cfg = AuthConfig {
            issuer: "https://issuer.example".to_string(),
            audience: "yaker".to_string(),
            keys: KeySource::File(PathBuf::from("unused")),
            client_claim: "azp".to_string(),
            grants_file: PathBuf::from("unused"),
        };
        Authenticator::new(
            &cfg,
            Keys::fixed(signer.jwks.clone()),
            Grants::parse(GRANTS).unwrap(),
        )
    }

    fn bearer(token: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {token}")).unwrap(),
        );
        headers
    }

    fn claims(client: &str) -> serde_json::Value {
        json!({
            "iss": "https://issuer.example",
            "aud": "yaker",
            "exp": now() + 300,
            "azp": client,
        })
    }

    #[tokio::test]
    async fn a_valid_token_maps_the_client_to_its_consumer() {
        let signer = Signer::new("k1");
        let auth = authenticator(&signer);
        let caller = auth
            .authorize(
                &bearer(&signer.token(claims("support-app"))),
                "handbook",
                Action::Read,
            )
            .await
            .unwrap();
        assert_eq!(caller.consumer, "support");
    }

    #[tokio::test]
    async fn write_does_not_imply_read_and_unknown_clients_are_forbidden() {
        let signer = Signer::new("k1");
        let auth = authenticator(&signer);
        let token = signer.token(claims("support-app"));
        let err = auth
            .authorize(&bearer(&token), "archive", Action::Read)
            .await
            .unwrap_err();
        assert_eq!(err.status, StatusCode::FORBIDDEN);
        assert!(
            auth.authorize(&bearer(&token), "archive", Action::Write)
                .await
                .is_ok()
        );
        let stranger = signer.token(claims("other-app"));
        let err = auth
            .authorize(&bearer(&stranger), "handbook", Action::Read)
            .await
            .unwrap_err();
        assert_eq!(err.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn wrong_audience_expiry_or_signer_is_rejected() {
        let signer = Signer::new("k1");
        let auth = authenticator(&signer);
        let mut wrong_audience = claims("support-app");
        wrong_audience["aud"] = json!("someone-else");
        let mut expired = claims("support-app");
        expired["exp"] = json!(now() - 120);
        let forged = Signer::new("k1").token(claims("support-app"));

        for token in [signer.token(wrong_audience), signer.token(expired), forged] {
            let err = auth
                .authorize(&bearer(&token), "handbook", Action::Read)
                .await
                .unwrap_err();
            assert_eq!(err.code, "invalid_token");
        }
        let err = auth
            .authorize(&HeaderMap::new(), "handbook", Action::Read)
            .await
            .unwrap_err();
        assert_eq!(err.code, "unauthenticated");
    }

    #[test]
    fn grants_files_reject_duplicates_and_unknown_actions() {
        let duplicate = format!("{GRANTS}\n[[clients]]\nid = \"support-app\"\nconsumer = \"x\"\n");
        assert!(Grants::parse(&duplicate).is_err());
        assert!(
            Grants::parse(
                "[[clients]]\nid=\"a\"\nconsumer=\"b\"\n[[clients.grants]]\ndomain=\"d\"\nactions=[\"delete\"]\n"
            )
            .is_err()
        );
        assert!(Grants::parse("[[clients]]\nid=\"a\"\nconsumer=\"has space\"\n").is_err());
    }
}
