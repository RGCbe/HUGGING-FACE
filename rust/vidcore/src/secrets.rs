//! Keys from environment variables, and the rules that say which host each key may be sent to.
//!
//! Owner's rule (CLAUDE.md): `HF_TOKEN` only to the owner's own Spaces and datasets, YouTube and ElevenLabs keys
//! only to their own APIs, and a key value is never printed. Every request names the key it wants; [`KeyRules`]
//! answers whether that key may go to that exact URL.

use reqwest::Url;
use reqwest::header::{AUTHORIZATION, HeaderName, HeaderValue};
use std::fmt;

/// A key value. It prints as `[redacted]` and cannot be cloned, compared or serialized.
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Secret {
        Secret(value)
    }

    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// How a key travels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Auth {
    /// `Authorization: Bearer <key>`.
    Bearer,
    /// A header of its own, such as `xi-api-key`.
    Header(String),
    /// The caller puts the value into a form body itself (YouTube OAuth).
    Body,
}

/// One key and the only place it may go.
#[derive(Debug, Clone)]
pub struct KeyRule {
    pub env: String,
    pub scheme: String,
    pub host: String,
    /// `None` means the scheme's default port.
    pub port: Option<u16>,
    pub path_prefixes: Vec<String>,
    pub auth: Auth,
}

#[derive(Debug, thiserror::Error)]
pub enum KeyError {
    #[error("key {0} is not set")]
    NotSet(String),
    #[error("key {env} may not be sent to {host}")]
    NotAllowed { env: String, host: String },
    #[error("no rule for key {0}")]
    NoRule(String),
    #[error("key {0} is sent in a request body, not a header")]
    NotAHeader(String),
}

fn rule(env: &str, host: &str, prefixes: &[&str], auth: Auth) -> KeyRule {
    KeyRule {
        env: env.to_string(),
        scheme: "https".to_string(),
        host: host.to_string(),
        port: None,
        path_prefixes: prefixes.iter().map(|p| p.to_string()).collect(),
        auth,
    }
}

/// The rule table from the design, section 6.9. Other variables get a rule in the phase that first needs them.
pub fn default_rules() -> Vec<KeyRule> {
    const HF_PATHS: &[&str] = &[
        "/api/datasets/Rggroups/",
        "/api/spaces/Rggroups/",
        "/api/models/Rggroups/",
        "/datasets/Rggroups/",
        "/spaces/Rggroups/",
        "/Rggroups/",
        "/api/repos/create",
        "/api/whoami-v2",
    ];
    let mut rules = Vec::new();
    for env in ["HF_TOKEN", "HF_READ_TOKEN"] {
        rules.push(rule(env, "huggingface.co", HF_PATHS, Auth::Bearer));
    }
    rules.push(rule(
        "ELEVENLABS_API_KEY",
        "api.elevenlabs.io",
        &["/"],
        Auth::Header("xi-api-key".to_string()),
    ));
    for env in ["CF_API_TOKEN", "CF_API_TOKEN_2", "CF_WORKERS_TOKEN"] {
        rules.push(rule(
            env,
            "api.cloudflare.com",
            &["/client/v4/"],
            Auth::Bearer,
        ));
    }
    rules.push(rule(
        "META_PAGE_TOKEN",
        "graph.facebook.com",
        &["/"],
        Auth::Bearer,
    ));
    for env in [
        "YT_CLIENT_SECRET",
        "YT_REFRESH_TOKEN_ADULT",
        "YT_CLIENT_SECRET_MOVIES",
        "YT_REFRESH_TOKEN_MOVIES",
    ] {
        rules.push(rule(env, "oauth2.googleapis.com", &["/token"], Auth::Body));
    }
    rules
}

impl KeyRule {
    fn matches(&self, url: &Url) -> bool {
        let port = self.port.or_else(|| default_port(&self.scheme));
        url.scheme() == self.scheme
            && url
                .host_str()
                .is_some_and(|h| h.eq_ignore_ascii_case(&self.host))
            && url.port_or_known_default() == port
            && self
                .path_prefixes
                .iter()
                .any(|p| url.path().starts_with(p.as_str()))
    }
}

fn default_port(scheme: &str) -> Option<u16> {
    match scheme {
        "https" => Some(443),
        "http" => Some(80),
        _ => None,
    }
}

/// The loaded keys, each with its rule, plus scan-only values (see [`KeyRules::with_scan_vars`]).
pub struct KeyRules {
    known: Vec<String>,
    pairs: Vec<(KeyRule, Secret)>,
    scan: Vec<(String, Secret)>,
}

/// Words that mark an environment variable as holding a secret, whatever its service.
const SECRET_WORDS: &[&str] = &["KEY", "TOKEN", "SECRET", "PASSWORD", "PASSWD", "CREDENTIAL"];

/// Whether `name=value` looks like a secret worth scanning for: the name holds one of [`SECRET_WORDS`] (and does not
/// name a file, a path, a folder or a git setting), and the value is at least 12 characters, has no white space and
/// is not a path. `rust/scripts/keyscan.sh` uses the same rule.
pub fn looks_secret(name: &str, value: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    let v = value.trim();
    SECRET_WORDS.iter().any(|w| upper.contains(w))
        && !["_FILE", "_PATH", "_DIR"]
            .iter()
            .any(|s| upper.ends_with(s))
        && !upper.starts_with("GIT_CONFIG_KEY_")
        && v.len() >= 12
        && !v.starts_with(['/', '~', '.'])
        && !v.contains(char::is_whitespace)
}

impl KeyRules {
    /// Loads every rule of [`default_rules`] whose environment variable is set and not empty, and every other
    /// variable that [`looks_secret`] as a scan-only value.
    pub fn from_env() -> KeyRules {
        let rules = default_rules();
        let known = rules.iter().map(|r| r.env.clone()).collect();
        let pairs = rules
            .into_iter()
            .filter_map(|r| {
                let v = std::env::var(&r.env).ok().filter(|v| !v.is_empty())?;
                Some((r, Secret::new(v)))
            })
            .collect();
        KeyRules {
            known,
            pairs,
            scan: Vec::new(),
        }
        .with_scan_vars(
            std::env::vars_os()
                .filter_map(|(n, v)| Some((n.into_string().ok()?, v.into_string().ok()?))),
        )
    }

    /// Builds rules from explicit pairs (tests, and rules added at run time).
    pub fn from_pairs(pairs: Vec<(KeyRule, Secret)>) -> KeyRules {
        let mut known: Vec<String> = default_rules().into_iter().map(|r| r.env).collect();
        known.extend(pairs.iter().map(|(r, _)| r.env.clone()));
        KeyRules {
            known,
            pairs,
            scan: Vec::new(),
        }
    }

    /// Adds every variable that [`looks_secret`] (and has no rule loaded) as a scan-only value: [`KeyRules::found_in`]
    /// finds it and [`KeyRules::redact`] hides it, but it is never sent anywhere.
    pub fn with_scan_vars(mut self, vars: impl IntoIterator<Item = (String, String)>) -> KeyRules {
        for (name, value) in vars {
            if looks_secret(&name, &value) && !self.pairs.iter().any(|(r, _)| r.env == name) {
                self.scan
                    .push((name, Secret::new(value.trim().to_string())));
            }
        }
        self
    }

    /// Every loaded value with its env name: rule keys first, then scan-only values.
    fn values(&self) -> impl Iterator<Item = (&str, &Secret)> {
        self.pairs
            .iter()
            .map(|(r, s)| (r.env.as_str(), s))
            .chain(self.scan.iter().map(|(n, s)| (n.as_str(), s)))
    }

    pub fn allowed(&self, env: &str, url: &Url) -> bool {
        self.pairs
            .iter()
            .any(|(r, _)| r.env == env && r.matches(url))
    }

    pub fn secret_for(&self, env: &str, url: &Url) -> Result<&Secret, KeyError> {
        Ok(&self.rule_for(env, url)?.1)
    }

    pub fn auth_header(&self, env: &str, url: &Url) -> Result<(HeaderName, HeaderValue), KeyError> {
        let (rule, secret) = self.rule_for(env, url)?;
        let (name, value) = match &rule.auth {
            Auth::Bearer => (AUTHORIZATION, format!("Bearer {}", secret.expose())),
            Auth::Header(h) => (
                HeaderName::from_bytes(h.as_bytes())
                    .map_err(|_| KeyError::NoRule(env.to_string()))?,
                secret.expose().to_string(),
            ),
            Auth::Body => return Err(KeyError::NotAHeader(env.to_string())),
        };
        let mut value =
            HeaderValue::from_str(&value).map_err(|_| KeyError::NotSet(env.to_string()))?;
        value.set_sensitive(true);
        Ok((name, value))
    }

    /// Replaces every loaded value (rule keys and scan-only values) in `text` with `[redacted:ENV]`.
    pub fn redact(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (env, secret) in self.values() {
            if !secret.expose().is_empty() {
                out = out.replace(secret.expose(), &format!("[redacted:{env}]"));
            }
        }
        out
    }

    /// The env name of the first loaded value (rule keys, then scan-only values) that appears in `bytes`.
    pub fn found_in(&self, bytes: &[u8]) -> Option<String> {
        self.values()
            .find(|(_, s)| {
                !s.expose().is_empty()
                    && memchr::memmem::find(bytes, s.expose().as_bytes()).is_some()
            })
            .map(|(env, _)| env.to_string())
    }

    fn rule_for(&self, env: &str, url: &Url) -> Result<&(KeyRule, Secret), KeyError> {
        if let Some(pair) = self
            .pairs
            .iter()
            .find(|(r, _)| r.env == env && r.matches(url))
        {
            return Ok(pair);
        }
        if self.pairs.iter().any(|(r, _)| r.env == env) {
            return Err(KeyError::NotAllowed {
                env: env.to_string(),
                host: url.host_str().unwrap_or("").to_string(),
            });
        }
        if self.known.iter().any(|k| k == env) {
            Err(KeyError::NotSet(env.to_string()))
        } else {
            Err(KeyError::NoRule(env.to_string()))
        }
    }
}
