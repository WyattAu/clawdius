//! Outbound URL policy: one guard for every place a credential or query
//! could leave the process over the wire in the clear.

/// Why a URL was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum InsecureUrl {
    /// Not http(s) at all (file:, ftp:, empty…).
    UnsupportedScheme(String),
    /// Plain http to a non-loopback host: credentials and payloads would
    /// traverse the network in the clear.
    CleartextRemote(String),
}

impl std::fmt::Display for InsecureUrl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedScheme(u) => {
                write!(f, "unsupported URL scheme (need http/https): {u}")
            },
            Self::CleartextRemote(u) => write!(
                f,
                "refusing cleartext http to a remote host (use https, or loopback for local services): {u}"
            ),
        }
    }
}

/// Enforce the outbound URL policy: `https://` always allowed; `http://`
/// only for loopback hosts (local dev services never leave the machine);
/// anything else refused.
///
/// # Errors
///
/// [`InsecureUrl`] naming the refused URL.
pub fn ensure_secure_url(url: &str) -> Result<(), InsecureUrl> {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("https://") {
        return Ok(());
    }
    if let Some(rest) = lower.strip_prefix("http://") {
        let host = rest.split(['/', ':', '?']).next().unwrap_or("");
        let loopback = matches!(host, "localhost" | "127.0.0.1" | "[::1]" | "::1");
        if loopback {
            return Ok(());
        }
        // Never echo the query string: it can carry tokens.
        let without_query = url.split('?').next().unwrap_or(url);
        return Err(InsecureUrl::CleartextRemote(without_query.to_string()));
    }
    Err(InsecureUrl::UnsupportedScheme(url.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_is_allowed() {
        assert!(ensure_secure_url("https://api.example.com/v1").is_ok());
    }

    #[test]
    fn loopback_http_is_allowed() {
        for url in [
            "http://localhost:3001/v1/chat/completions",
            "http://127.0.0.1:8080/x",
            "http://[::1]:9000/y",
        ] {
            assert!(ensure_secure_url(url).is_ok(), "{url}");
        }
    }

    #[test]
    fn remote_cleartext_is_refused() {
        let err = ensure_secure_url("http://api.example.com/v1?token=x").expect_err("refused");
        assert!(matches!(err, InsecureUrl::CleartextRemote(_)));
        // The message must not echo query strings (could carry tokens).
        assert!(!err.to_string().contains("token=x"), "{err}");
    }

    #[test]
    fn other_schemes_are_refused() {
        assert!(matches!(
            ensure_secure_url("ftp://x"),
            Err(InsecureUrl::UnsupportedScheme(_))
        ));
        assert!(ensure_secure_url("").is_err());
    }

    #[test]
    fn case_insensitive_scheme() {
        assert!(ensure_secure_url("HTTPS://api.example.com").is_ok());
    }
}
