//! mirror-sync — pacman mirror manager CLI.
//!
//! Reads a mirror list (one `url country` pair per line, `#` comments),
//! optionally probes each mirror's TCP reachability for real latency,
//! ranks by score, and emits a pacman-format mirrorlist.
//!
//! Usage: sigmaos-mirror-sync [--probe] [--repos core,extra] <mirror-file|->

use sigmaos_mirror_sync::{generate_mirrorlist, rank, Mirror, MirrorStatus};
use std::env;
use std::io::Read;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

const USAGE: &str =
    "usage: sigmaos-mirror-sync [--probe] [--repos core,extra,community,multilib] <mirror-file|->";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

/// Extract `host` from a mirror URL for probing.
fn host_of(url: &str) -> Option<String> {
    let rest = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/');
    let host = rest.split('/').next()?;
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}

/// Measure TCP connect latency to `host:443`; marks mirror Up/Down.
fn probe(m: &mut Mirror) {
    let Some(host) = host_of(&m.url) else {
        m.status = MirrorStatus::Down;
        return;
    };
    let addr = format!("{host}:443");
    let start = Instant::now();
    let ok = addr
        .to_socket_addrs()
        .ok()
        .and_then(|mut it| it.next())
        .and_then(|sa| TcpStream::connect_timeout(&sa, Duration::from_secs(5)).ok())
        .is_some();
    if ok {
        m.latency_ms = Some(start.elapsed().as_millis() as u32);
        m.status = MirrorStatus::Up;
    } else {
        m.status = MirrorStatus::Down;
    }
}

fn main() {
    let mut probe_mode = false;
    let mut repos = vec!["core".to_string(), "extra".to_string()];
    let mut file: Option<String> = None;

    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--probe" => probe_mode = true,
            "--repos" => {
                i += 1;
                let Some(v) = args.get(i) else { usage() };
                repos = v.split(',').map(|s| s.trim().to_string()).collect();
            }
            "-h" | "--help" => help(),
            other if file.is_none() => file = Some(other.to_string()),
            _ => usage(),
        }
        i += 1;
    }
    let Some(file) = file else { usage() };

    let text = if file == "-" {
        let mut s = String::new();
        if std::io::stdin().read_to_string(&mut s).is_err() {
            eprintln!("mirror-sync: failed to read stdin");
            std::process::exit(1);
        }
        s
    } else {
        match std::fs::read_to_string(&file) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("mirror-sync: {file}: {e}");
                std::process::exit(1);
            }
        }
    };

    let mut mirrors = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let (Some(url), Some(country)) = (parts.next(), parts.next()) else {
            eprintln!("mirror-sync: {}:{}: expected 'url country'", file, n + 1);
            std::process::exit(1);
        };
        mirrors.push(Mirror::new(url, country));
    }
    if mirrors.is_empty() {
        eprintln!("mirror-sync: no mirrors found in {file}");
        std::process::exit(1);
    }

    if probe_mode {
        for m in &mut mirrors {
            probe(m);
        }
        let up = mirrors
            .iter()
            .filter(|m| m.status == MirrorStatus::Up)
            .count();
        eprintln!(
            "mirror-sync: probe {up}/{} mirrors reachable",
            mirrors.len()
        );
    }

    let ranked = rank(&mirrors);
    let repo_refs: Vec<&str> = repos.iter().map(String::as_str).collect();
    print!("{}", generate_mirrorlist(&ranked, &repo_refs, 3));
}
