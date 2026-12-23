# SigmaOS-mirror-sync

> mirror-sync — pacman mirror selection

Measures mirror latency and generates `mirrorlist` files for the SigmaOS
pacman repositories, keeping package downloads on the fastest reachable
mirror.

## Details

- **Kind:** binary + library (`sigmaos-mirror-sync`)
- **Language:** Rust
- **Maturity:** Beta — `cargo test` green
- **Depends on:** `SigmaOS-userland`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-mirror-sync --probe [--repos core,extra,...]
sigmaos-mirror-sync --help
```

Provides the `mirror-model`, `latency-probe`, and `mirrorlist-gen`
contracts declared in `COMPONENT.toml`.

## What's next

Hardware and runtime integration — see `COMPONENT.toml`.

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-pkgs](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgs)

## Depends on

- [SigmaOS-userland](https://github.com/AaryanSinghChauhan09/SigmaOS-userland) — SigmaOS userland — the user-space layer of the sovereign, auditable Arch-based distribution
