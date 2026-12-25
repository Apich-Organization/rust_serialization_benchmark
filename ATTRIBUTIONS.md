# Attributions & Upstream Acknowledgments

This repository (`Apich-Organization/rust_serialization_benchmark`) is an actively maintained continuation and modernization of [`djkoloski/rust_serialization_benchmark`](https://github.com/djkoloski/rust_serialization_benchmark), licensed under the MIT License.

## Upstream Maintainers & Contributors

We gratefully acknowledge the original author and maintainers who designed the core benchmark datasets, adapters, and comparison tooling:

- **David Koloski** ([`@djkoloski`](https://github.com/djkoloski)) — original creator and maintainer
- **mumbleskates** ([`@mumbleskates`](https://github.com/mumbleskates)) — maintainer
- **finnbear** ([`@finnbear`](https://github.com/finnbear)) — maintainer
- All upstream contributors to `djkoloski/rust_serialization_benchmark`

## Apich Organization Modernization

Apich Organization maintains this fork to keep Rust serialization benchmarks current across modern Rust toolchains, add stricter payload coverage (`telemetry`) and statistical aggregation (confidence intervals, geometric means, compression throughput), and host the bilingual Leptos SSG/Hydrate benchmark hub at [`https://benchmark.apich.org/`](https://benchmark.apich.org/).

## Third-Party Tooling & Assets

- **Criterion.rs** — statistically rigorous micro-benchmarking
- **Leptos** — static site generation and WASM hydration for `pages/`
- **Self-hosted fonts** (`Inter`, `Newsreader`, `JetBrains Mono`) — bundled in `pages/assets/fonts/`
- **Schema compilers** (`protoc`, `capnp`, `flatc`) — used for cross-language schema code generation
