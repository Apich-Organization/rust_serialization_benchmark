# Contributing to Apich Rust Serialization Benchmark

[简体中文](CONTRIBUTING.zh-CN.md)

We welcome contributions that keep these benchmarks accurate, fair, reproducible, and up to date.

## Build and verify locally

Use Rust nightly (matching `rust-toolchain.toml`), `wasm32-unknown-unknown`, and `trunk` (for the interactive website under `pages/`).

```console
cargo test -p schema -p parser -p formatter
cargo test --test strict_roundtrip
cargo check --benches
```

To run the full benchmark suite and regenerate `README.md` and `README.zh-CN.md`:

```console
cargo run --locked -p bencher
```

## Choose the checks for your change

| Change | Sources and tests | Relevant checks |
|---|---|---|
| Crate adapter or benchmark harness | `src/bench_*.rs`, `benches/bench.rs`, `Cargo.toml` | `cargo check --benches` and `cargo test --test strict_roundtrip` |
| Dataset or schema definition | `src/datasets/*`, `build.rs`, `protobuf4-generated/` | `cargo check --features regenerate` and `cargo test --test strict_roundtrip` |
| Parser, schema, or README formatter | `tools/schema/`, `tools/parser/`, `tools/formatter/` | `cargo test -p schema -p parser -p formatter` |
| Interactive website (`benchmark.apich.org`) | `pages/` | `cd pages && trunk build --release --features hydrate && cargo run --features ssr --bin ssg -- dist /pkg/apich-benchmark-site.js /assets/css/style.css` |
| Documentation | `tools/README*.template`, `*.md` | Regenerate `README.md` / `README.zh-CN.md` with `formatter` rather than editing generated files by hand |

## Updating, adding, and removing crates

### Updating crates

- Update to the most recently published semver-compatible stable release (do not update to prerelease versions unless a crate has no stable release).
- Enforce a **7-day cooldown**: the target version must have been published for at least one week.
- Keep updates minimal and isolated: update one serialization framework per pull request.

### Adding crates

- Only add actively maintained crates with clear public documentation and reproducible builds.
- Include a contact handle (or maintainer acknowledgment) willing to help keep the adapter working across dataset or toolchain updates.
- Implement all applicable datasets fairly, including `PartialEq` round-trip verification and `BorrowableData` / zero-copy variants where supported.

### Removal policy

Unmaintained or repeatedly failing crates that cannot be resolved cleanly may be removed to keep the benchmark suite healthy.

## AI-assisted development

Contributions may use AI-assisted coding tools provided the result is clean, accurate, and thoroughly verified. Disclose AI assistance in your pull request description, and ensure all discussions follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Submit the change

Describe the user-visible or benchmark impact and list the commands you ran. For confidential reports, use the [security policy](SECURITY.md).

To submit a signed commit with a Developer Certificate of Origin (DCO) sign-off, configure your Git identity and signing key, stage your change, and run `git commit -s -S`. Check both with `git log -1 --show-signature --format=full`. [DCO 1.1](https://developercertificate.org/) · [Git commit options](https://git-scm.com/docs/git-commit)
