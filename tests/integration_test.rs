//! Integration tests for sigmaos-omarchy-mirror.

use sigmaos_omarchy_mirror::{Mirror, MirrorStatus, generate_mirrorlist, rank};

#[test]
fn test_select_and_generate() {
    let mut m = Mirror::new("m1", "US");
    m.latency_ms = Some(10); m.status = MirrorStatus::Up;
    let ms = vec![m];
    let r = rank(&ms);
    let ml = generate_mirrorlist(&r, &["core"], 1);
    assert!(ml.contains("Server = https://m1/core"));
}
