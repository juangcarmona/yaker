//! Deployment settings, read once at startup from `YAKER_*` variables.

use std::{fmt, net::SocketAddr, path::PathBuf, time::Duration};

use reqwest::Url;

pub const PREFIX: &str = "YAKER_";

/// A startup refusal that names the offending setting.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{setting} {reason}")]
pub struct ConfigError {
    pub setting: String,
    pub reason: String,
}

impl ConfigError {
    fn new(name: &str, reason: impl Into<String>) -> Self {
        Self {
            setting: format!("{PREFIX}{name}"),
            reason: reason.into(),
        }
    }
}

/// A value that must never appear in logs or debug output.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub bind: SocketAddr,
    pub database_url: Secret,
    pub database_max_connections: u32,
    pub auth: AuthConfig,
    pub limits: Limits,
    pub split_plain: SplitProfile,
    pub split_markdown: SplitProfile,
    pub embeddings: EmbeddingsConfig,
    pub index: IndexConfig,
    pub retention: RetentionConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeySource {
    Url(Url),
    File(PathBuf),
}

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub issuer: String,
    pub audience: String,
    pub keys: KeySource,
    pub client_claim: String,
    pub grants_file: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    pub max_bytes_text_plain: usize,
    pub max_bytes_text_markdown: usize,
    pub max_query_chars: usize,
    pub max_results: usize,
    pub default_results: usize,
    pub max_pending_per_scope: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitProfile {
    pub size: usize,
    pub overlap: usize,
}

#[derive(Debug, Clone)]
pub struct EmbeddingsConfig {
    pub base_url: Url,
    pub api_key: Option<Secret>,
    pub model: String,
    pub model_aliases: Vec<String>,
    pub profile: String,
    pub dimensions: usize,
    pub document_prefix: String,
    pub query_prefix: String,
    pub batch_size: usize,
    pub timeout: Duration,
    pub search_timeout: Duration,
}

#[derive(Debug, Clone)]
pub struct IndexConfig {
    pub concurrency: usize,
    pub lease: Duration,
    pub poll_interval: Duration,
}

#[derive(Debug, Clone)]
pub struct RetentionConfig {
    pub erasure_period: Option<Duration>,
    pub purge_interval: Duration,
    pub withdrawal_journal: PathBuf,
    pub require_withdrawal_journal: bool,
}

pub const MAX_DIMENSIONS: usize = 16_000;

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Reads settings through `get`, which receives the full variable name.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let r = Reader { get };

        let bind = r
            .text("BIND")
            .unwrap_or_else(|| "0.0.0.0:8080".to_string())
            .parse()
            .map_err(|_| ConfigError::new("BIND", "must be an address such as 0.0.0.0:8080"))?;

        let keys = match (r.text("AUTH_JWKS_URL"), r.text("AUTH_JWKS_FILE")) {
            (Some(url), None) => KeySource::Url(
                Url::parse(&url).map_err(|_| ConfigError::new("AUTH_JWKS_URL", "must be a URL"))?,
            ),
            (None, Some(file)) => KeySource::File(PathBuf::from(file)),
            _ => {
                return Err(ConfigError::new(
                    "AUTH_JWKS_URL",
                    "or YAKER_AUTH_JWKS_FILE must be set, but not both",
                ));
            }
        };

        let auth = AuthConfig {
            issuer: r.required("AUTH_ISSUER")?,
            audience: r.required("AUTH_AUDIENCE")?,
            keys,
            client_claim: r
                .text("AUTH_CLIENT_CLAIM")
                .unwrap_or_else(|| "sub".to_string()),
            grants_file: PathBuf::from(r.required("GRANTS_FILE")?),
        };

        let limits = Limits {
            max_bytes_text_plain: r.positive("MAX_BYTES_TEXT_PLAIN", 1_048_576)?,
            max_bytes_text_markdown: r.positive("MAX_BYTES_TEXT_MARKDOWN", 1_048_576)?,
            max_query_chars: r.positive("MAX_QUERY_CHARS", 2_000)?,
            max_results: r.positive("MAX_RESULTS", 20)?,
            default_results: r.positive("DEFAULT_RESULTS", 5)?,
            max_pending_per_scope: r.positive("MAX_PENDING_PER_SCOPE", 100)? as i64,
        };
        if limits.default_results > limits.max_results {
            return Err(ConfigError::new(
                "DEFAULT_RESULTS",
                "must not exceed YAKER_MAX_RESULTS",
            ));
        }

        let split_plain = r.split("TEXT_PLAIN")?;
        let split_markdown = r.split("TEXT_MARKDOWN")?;

        let embeddings = r.embeddings()?;

        let index = IndexConfig {
            concurrency: r.positive("INDEX_CONCURRENCY", 2)?,
            lease: r.duration("INDEX_LEASE", Duration::from_secs(300))?,
            poll_interval: r.duration("INDEX_POLL_INTERVAL", Duration::from_secs(1))?,
        };

        let retention = RetentionConfig {
            erasure_period: r.optional_duration("ERASURE_PERIOD")?,
            purge_interval: r.duration("PURGE_INTERVAL", Duration::from_secs(3600))?,
            require_withdrawal_journal: r.flag("REQUIRE_WITHDRAWAL_JOURNAL")?,
            withdrawal_journal: PathBuf::from(
                r.text("WITHDRAWAL_JOURNAL")
                    .unwrap_or_else(|| "var/withdrawals.jsonl".to_string()),
            ),
        };

        Ok(Self {
            bind,
            database_url: Secret(r.required("DATABASE_URL")?),
            database_max_connections: r.positive("DATABASE_MAX_CONNECTIONS", 10)? as u32,
            auth,
            limits,
            split_plain,
            split_markdown,
            embeddings,
            index,
            retention,
        })
    }

    pub fn max_bytes(&self, media: crate::source::MediaType) -> usize {
        match media {
            crate::source::MediaType::Plain => self.limits.max_bytes_text_plain,
            crate::source::MediaType::Markdown => self.limits.max_bytes_text_markdown,
        }
    }

    pub fn split_profile(&self, media: crate::source::MediaType) -> SplitProfile {
        match media {
            crate::source::MediaType::Plain => self.split_plain,
            crate::source::MediaType::Markdown => self.split_markdown,
        }
    }
}

struct Reader<F> {
    get: F,
}

impl<F: Fn(&str) -> Option<String>> Reader<F> {
    /// The raw value, untrimmed so that prefixes can keep trailing spaces.
    fn raw(&self, name: &str) -> Option<String> {
        (self.get)(&format!("{PREFIX}{name}")).filter(|v| !v.is_empty())
    }

    fn text(&self, name: &str) -> Option<String> {
        self.raw(name)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    }

    fn required(&self, name: &str) -> Result<String, ConfigError> {
        self.text(name)
            .ok_or_else(|| ConfigError::new(name, "is required"))
    }

    fn integer(&self, name: &str) -> Result<Option<i64>, ConfigError> {
        self.text(name)
            .map(|v| {
                v.parse::<i64>()
                    .map_err(|_| ConfigError::new(name, "must be a whole number"))
            })
            .transpose()
    }

    fn positive(&self, name: &str, default: usize) -> Result<usize, ConfigError> {
        match self.integer(name)? {
            None => Ok(default),
            Some(n) if n <= 0 => Err(ConfigError::new(name, "must be greater than zero")),
            Some(n) => usize::try_from(n).map_err(|_| ConfigError::new(name, "is too large")),
        }
    }

    fn non_negative(&self, name: &str, default: usize) -> Result<usize, ConfigError> {
        match self.integer(name)? {
            None => Ok(default),
            Some(n) if n < 0 => Err(ConfigError::new(name, "must not be negative")),
            Some(n) => usize::try_from(n).map_err(|_| ConfigError::new(name, "is too large")),
        }
    }

    fn optional_duration(&self, name: &str) -> Result<Option<Duration>, ConfigError> {
        let Some(value) = self.text(name) else {
            return Ok(None);
        };
        let parsed = humantime::parse_duration(&value)
            .map_err(|_| ConfigError::new(name, "must be a duration such as 30s, 5m or 90d"))?;
        if parsed.is_zero() {
            return Err(ConfigError::new(name, "must be greater than zero"));
        }
        Ok(Some(parsed))
    }

    fn duration(&self, name: &str, default: Duration) -> Result<Duration, ConfigError> {
        Ok(self.optional_duration(name)?.unwrap_or(default))
    }

    fn flag(&self, name: &str) -> Result<bool, ConfigError> {
        match self
            .text(name)
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            None | Some("false") | Some("0") => Ok(false),
            Some("true") | Some("1") => Ok(true),
            Some(_) => Err(ConfigError::new(name, "must be true or false")),
        }
    }

    fn split(&self, format: &str) -> Result<SplitProfile, ConfigError> {
        let size_name = format!("SPLIT_{format}_SIZE");
        let overlap_name = format!("SPLIT_{format}_OVERLAP");
        let size = self.positive(&size_name, 1200)?;
        let overlap = self.non_negative(&overlap_name, 200)?;
        if overlap >= size {
            return Err(ConfigError::new(
                &overlap_name,
                format!("must be smaller than {PREFIX}{size_name}"),
            ));
        }
        Ok(SplitProfile { size, overlap })
    }

    fn embeddings(&self) -> Result<EmbeddingsConfig, ConfigError> {
        let raw_url = self.required("EMBEDDINGS_BASE_URL")?;
        let base_url = Url::parse(raw_url.trim_end_matches('/'))
            .map_err(|_| ConfigError::new("EMBEDDINGS_BASE_URL", "must be a URL"))?;
        let plaintext_allowed = self.flag("EMBEDDINGS_ALLOW_PLAINTEXT")?;
        match base_url.scheme() {
            "https" => {}
            "http" if plaintext_allowed || is_loopback(&base_url) => {}
            "http" => {
                return Err(ConfigError::new(
                    "EMBEDDINGS_BASE_URL",
                    "must use https unless it points at this machine or YAKER_EMBEDDINGS_ALLOW_PLAINTEXT=true",
                ));
            }
            _ => {
                return Err(ConfigError::new(
                    "EMBEDDINGS_BASE_URL",
                    "must use http or https",
                ));
            }
        }

        let profile = self.required("EMBEDDINGS_PROFILE")?;
        if profile.len() > 128
            || !profile
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '-'))
        {
            return Err(ConfigError::new(
                "EMBEDDINGS_PROFILE",
                "must be 1 to 128 letters, digits, '.', '_', ':' or '-'",
            ));
        }

        let dimensions = match self.integer("EMBEDDINGS_DIMENSIONS")? {
            None => return Err(ConfigError::new("EMBEDDINGS_DIMENSIONS", "is required")),
            Some(n) if n <= 0 => {
                return Err(ConfigError::new(
                    "EMBEDDINGS_DIMENSIONS",
                    "must be greater than zero",
                ));
            }
            Some(n) if n as usize > MAX_DIMENSIONS => {
                return Err(ConfigError::new(
                    "EMBEDDINGS_DIMENSIONS",
                    format!("must not exceed {MAX_DIMENSIONS}"),
                ));
            }
            Some(n) => n as usize,
        };

        let model_aliases = self
            .text("EMBEDDINGS_MODEL_ALIASES")
            .map(|v| {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        Ok(EmbeddingsConfig {
            base_url,
            api_key: self.text("EMBEDDINGS_API_KEY").map(Secret),
            model: self.required("EMBEDDINGS_MODEL")?,
            model_aliases,
            profile,
            dimensions,
            document_prefix: self.raw("EMBEDDINGS_DOCUMENT_PREFIX").unwrap_or_default(),
            query_prefix: self.raw("EMBEDDINGS_QUERY_PREFIX").unwrap_or_default(),
            batch_size: self.positive("EMBEDDINGS_BATCH_SIZE", 16)?,
            timeout: self.duration("EMBEDDINGS_TIMEOUT", Duration::from_secs(30))?,
            search_timeout: self.duration("SEARCH_EMBEDDING_TIMEOUT", Duration::from_secs(10))?,
        })
    }
}

fn is_loopback(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    host.trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<std::net::IpAddr>()
        .is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn base() -> HashMap<&'static str, &'static str> {
        HashMap::from([
            ("YAKER_DATABASE_URL", "postgres://localhost/yaker"),
            ("YAKER_AUTH_ISSUER", "https://issuer.example"),
            ("YAKER_AUTH_AUDIENCE", "yaker"),
            ("YAKER_AUTH_JWKS_FILE", "jwks.json"),
            ("YAKER_GRANTS_FILE", "grants.toml"),
            ("YAKER_EMBEDDINGS_BASE_URL", "https://embeddings.example/v1"),
            ("YAKER_EMBEDDINGS_MODEL", "text-embed"),
            ("YAKER_EMBEDDINGS_PROFILE", "text-embed:v1"),
            ("YAKER_EMBEDDINGS_DIMENSIONS", "768"),
        ])
    }

    fn load(vars: &HashMap<&str, &str>) -> Result<Config, ConfigError> {
        Config::from_lookup(|k| vars.get(k).map(|v| v.to_string()))
    }

    fn refusal(name: &str, value: &str) -> ConfigError {
        let mut vars = base();
        vars.insert(name, value);
        load(&vars).expect_err("setting should be refused")
    }

    #[test]
    fn defaults_match_the_documented_values() {
        let cfg = load(&base()).unwrap();
        assert_eq!(cfg.limits.max_bytes_text_plain, 1_048_576);
        assert_eq!(cfg.limits.max_bytes_text_markdown, 1_048_576);
        assert_eq!(cfg.limits.max_query_chars, 2_000);
        assert_eq!(cfg.limits.max_results, 20);
        assert_eq!(cfg.limits.default_results, 5);
        assert_eq!(
            cfg.split_markdown,
            SplitProfile {
                size: 1200,
                overlap: 200
            }
        );
        assert_eq!(cfg.retention.erasure_period, None);
        assert_eq!(cfg.auth.client_claim, "sub");
    }

    #[test]
    fn zero_or_negative_limits_refuse_startup_and_name_the_setting() {
        for value in ["0", "-1"] {
            let err = refusal("YAKER_MAX_BYTES_TEXT_MARKDOWN", value);
            assert_eq!(err.setting, "YAKER_MAX_BYTES_TEXT_MARKDOWN");
        }
        assert_eq!(
            refusal("YAKER_MAX_QUERY_CHARS", "0").setting,
            "YAKER_MAX_QUERY_CHARS"
        );
        assert_eq!(
            refusal("YAKER_MAX_RESULTS", "-5").setting,
            "YAKER_MAX_RESULTS"
        );
        assert_eq!(
            refusal("YAKER_ERASURE_PERIOD", "0s").setting,
            "YAKER_ERASURE_PERIOD"
        );
    }

    #[test]
    fn default_results_above_the_maximum_refuse_startup() {
        let mut vars = base();
        vars.insert("YAKER_MAX_RESULTS", "10");
        vars.insert("YAKER_DEFAULT_RESULTS", "11");
        assert_eq!(load(&vars).unwrap_err().setting, "YAKER_DEFAULT_RESULTS");
    }

    #[test]
    fn overlap_must_be_smaller_than_the_passage() {
        let mut vars = base();
        vars.insert("YAKER_SPLIT_TEXT_PLAIN_SIZE", "300");
        vars.insert("YAKER_SPLIT_TEXT_PLAIN_OVERLAP", "300");
        assert_eq!(
            load(&vars).unwrap_err().setting,
            "YAKER_SPLIT_TEXT_PLAIN_OVERLAP"
        );
    }

    #[test]
    fn plaintext_embeddings_need_loopback_or_explicit_permission() {
        assert_eq!(
            refusal("YAKER_EMBEDDINGS_BASE_URL", "http://litellm:4000/v1").setting,
            "YAKER_EMBEDDINGS_BASE_URL"
        );
        let mut vars = base();
        vars.insert("YAKER_EMBEDDINGS_BASE_URL", "http://localhost:4000/v1");
        assert!(load(&vars).is_ok());
        vars.insert("YAKER_EMBEDDINGS_BASE_URL", "http://litellm:4000/v1");
        vars.insert("YAKER_EMBEDDINGS_ALLOW_PLAINTEXT", "true");
        assert!(load(&vars).is_ok());
    }

    #[test]
    fn exactly_one_key_source_is_required() {
        let mut vars = base();
        vars.insert("YAKER_AUTH_JWKS_URL", "https://issuer.example/jwks");
        assert_eq!(load(&vars).unwrap_err().setting, "YAKER_AUTH_JWKS_URL");
        vars.remove("YAKER_AUTH_JWKS_URL");
        vars.remove("YAKER_AUTH_JWKS_FILE");
        assert_eq!(load(&vars).unwrap_err().setting, "YAKER_AUTH_JWKS_URL");
    }

    #[test]
    fn profile_and_dimensions_are_validated() {
        assert_eq!(
            refusal("YAKER_EMBEDDINGS_PROFILE", "has space").setting,
            "YAKER_EMBEDDINGS_PROFILE"
        );
        assert_eq!(
            refusal("YAKER_EMBEDDINGS_DIMENSIONS", "16001").setting,
            "YAKER_EMBEDDINGS_DIMENSIONS"
        );
        assert_eq!(
            refusal("YAKER_EMBEDDINGS_DIMENSIONS", "0").setting,
            "YAKER_EMBEDDINGS_DIMENSIONS"
        );
    }

    #[test]
    fn prefixes_keep_their_trailing_space() {
        let mut vars = base();
        vars.insert("YAKER_EMBEDDINGS_QUERY_PREFIX", "query: ");
        assert_eq!(load(&vars).unwrap().embeddings.query_prefix, "query: ");
    }

    #[test]
    fn secrets_are_redacted_in_debug_output() {
        let mut vars = base();
        vars.insert("YAKER_EMBEDDINGS_API_KEY", "sk-very-secret");
        let printed = format!("{:?}", load(&vars).unwrap());
        assert!(!printed.contains("sk-very-secret"));
        assert!(!printed.contains("postgres://"));
    }
}
