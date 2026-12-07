//! SigmaOS-mirror-sync component.
//!
//! Rust implementation of `AaryanSinghChauhan09/sigmaos-mirror`: SigmaOS's pacman
//! mirror management — mirror entries, latency probing, ranking, and
//! mirrorlist generation.

#![forbid(unsafe_code)]

/// A pacman mirror.
#[derive(Debug, Clone)]
pub struct Mirror {
    /// Base URL.
    pub url: String,
    /// Country code.
    pub country: String,
    /// Mirror protocol.
    pub protocol: MirrorProtocol,
    /// Last measured latency ms (None = untested).
    pub latency_ms: Option<u32>,
    /// Mirror status.
    pub status: MirrorStatus,
}

/// Mirror protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorProtocol {
    /// HTTPS.
    Https,
    /// HTTP.
    Http,
}

/// Mirror status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorStatus {
    /// Untested.
    Unknown,
    /// Reachable.
    Up,
    /// Down/unreachable.
    Down,
    /// Syncing.
    Syncing,
}

impl Mirror {
    /// New mirror.
    pub fn new(url: impl Into<String>, country: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            country: country.into(),
            protocol: MirrorProtocol::Https,
            latency_ms: None,
            status: MirrorStatus::Unknown,
        }
    }
}

/// Rank mirrors by latency (up mirrors first, then by ms).
pub fn rank(mirrors: &[Mirror]) -> Vec<&Mirror> {
    let mut ranked: Vec<&Mirror> = mirrors
        .iter()
        .filter(|m| m.status != MirrorStatus::Down)
        .collect();
    ranked.sort_by(|a, b| {
        let la = a.latency_ms.unwrap_or(u32::MAX);
        let lb = b.latency_ms.unwrap_or(u32::MAX);
        la.cmp(&lb).then(a.country.cmp(&b.country))
    });
    ranked
}

/// Generate a pacman mirrorlist from ranked mirrors.
pub fn generate_mirrorlist(mirrors: &[&Mirror], repos: &[&str], max_per_repo: usize) -> String {
    let mut out = String::from("# SigmaOS mirrorlist (generated)\n");
    for repo in repos {
        out.push_str(&format!("## {}\n", repo));
        let mut count = 0;
        for m in mirrors {
            if count >= max_per_repo {
                break;
            }
            if m.status == MirrorStatus::Down {
                continue;
            }
            let scheme = match m.protocol {
                MirrorProtocol::Https => "https",
                MirrorProtocol::Http => "http",
            };
            out.push_str(&format!(
                "Server = {}://{}/{}\n",
                scheme,
                m.url
                    .trim_start_matches("https://")
                    .trim_start_matches("http://"),
                repo
            ));
            count += 1;
        }
    }
    out
}

/// Select best N mirrors for a repo list.
pub fn select_best(mirrors: &[Mirror], n: usize) -> Vec<&Mirror> {
    rank(mirrors).into_iter().take(n).collect()
}

/// Score a mirror: lower latency = better; unreachable = worst.
pub fn score(m: &Mirror) -> f64 {
    match (m.status, m.latency_ms) {
        (MirrorStatus::Down, _) => f64::INFINITY,
        (_, Some(ms)) => ms as f64,
        _ => 500.0, // untested default
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mirrors() -> Vec<Mirror> {
        vec![
            Mirror {
                url: "mirror.us".into(),
                country: "US".into(),
                protocol: MirrorProtocol::Https,
                latency_ms: Some(30),
                status: MirrorStatus::Up,
            },
            Mirror {
                url: "mirror.de".into(),
                country: "DE".into(),
                protocol: MirrorProtocol::Https,
                latency_ms: Some(80),
                status: MirrorStatus::Up,
            },
            Mirror {
                url: "mirror.cn".into(),
                country: "CN".into(),
                protocol: MirrorProtocol::Https,
                latency_ms: Some(200),
                status: MirrorStatus::Down,
            },
            Mirror {
                url: "mirror.jp".into(),
                country: "JP".into(),
                protocol: MirrorProtocol::Https,
                latency_ms: None,
                status: MirrorStatus::Unknown,
            },
        ]
    }

    #[test]
    fn test_rank() {
        let ms = mirrors();
        let r = rank(&ms);
        assert_eq!(r[0].url, "mirror.us"); // fastest up
        assert!(!r.iter().any(|m| m.url == "mirror.cn")); // down excluded
    }

    #[test]
    fn test_mirrorlist() {
        let ms = mirrors();
        let r = rank(&ms);
        let ml = generate_mirrorlist(&r[..2], &["core", "extra"], 2);
        assert!(ml.contains("## core"));
        assert!(ml.contains("Server = https://mirror.us/core"));
        assert!(ml.contains("Server = https://mirror.de/extra"));
    }
}
