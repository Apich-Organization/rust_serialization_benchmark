# AGENTS.md — Repository Guide for AI Agents

## Overview
This repository (`Apich-Organization/rust_serialization_benchmark`) is Apich Organization's actively maintained fork of `rust_serialization_benchmark`, powering **Apich Benchmarks** at `https://benchmark.apich.org/`.

## Layout
- `src/` — Dataset generators (`log`, `mesh`, `minecraft_savedata`, `mk48`, `telemetry`) and per-crate benchmark adapters (`src/bench_*.rs`).
- `benches/bench.rs` — Criterion benchmark runner.
- `tests/strict_roundtrip.rs` — Deterministic generation and round-trip verification tests.
- `tools/schema/` — Shared JSON schema + statistical helpers (`stats::compute_cross_dataset_summary`, `throughput_mb_s`, `geometric_mean`).
- `tools/parser/` — Parses Criterion + compression logs into `benchmark_results/*.json` (including 95% confidence intervals).
- `tools/formatter/` — Generates `README.md` (EN) and `README.zh-CN.md` (ZH-CN) from `tools/README*.template`.
- `tools/bencher/` — Runs `cargo bench`, `parser`, and `formatter`.
- `pages/` — Bilingual (EN / ZH-CN) Leptos 0.8 SSG + Hydrate web application for `benchmark.apich.org`.

## Rules
- Never edit `README.md` or `README.zh-CN.md` directly; edit `tools/README.md.template` / `tools/README.zh-CN.md.template` and regenerate with `formatter`.
- Keep documentation bilingual (English and Simplified Chinese).
- Keep `pages/` aligned with Apich Organization's Daylight/Nightfall design system, SEO metadata, `llms.txt`, and `.md` route mirrors.

## Common Commands
- `cargo test -p schema -p parser -p formatter`
- `cargo test --test strict_roundtrip`
- `cargo check --benches`
- `cd pages && trunk build --release --features hydrate && cargo run --features ssr --bin ssg -- dist /pkg/apich-benchmark-site.js /assets/css/style.css`
