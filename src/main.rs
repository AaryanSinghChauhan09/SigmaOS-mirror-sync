//! mirror-sync — pacman mirror manager CLI.

use sigmaos_mirror_sync::{generate_mirrorlist, rank, Mirror, MirrorProtocol, MirrorStatus};

fn main() {
    let mut ms = vec![
        Mirror::new("mirror.us", "US"),
        Mirror::new("mirror.de", "DE"),
    ];
    ms[0].latency_ms = Some(30);
    ms[0].status = MirrorStatus::Up;
    ms[1].latency_ms = Some(80);
    ms[1].status = MirrorStatus::Up;
    let r = rank(&ms);
    print!("{}", generate_mirrorlist(&r, &["core", "extra"], 3));
    let _ = MirrorProtocol::Https;
}
