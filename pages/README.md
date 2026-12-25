# Apich Benchmarks Web Application (`benchmark.apich.org`)

Bilingual (English / Simplified Chinese) Leptos 0.8 SSG + Hydrate web application for [`https://benchmark.apich.org/`](https://benchmark.apich.org/).

## Build Locally

```console
cd pages
trunk build --release --features hydrate
cargo run --features ssr --bin ssg -- dist /pkg/apich-benchmark-site.js /assets/css/style.css
```

The static output in `pages/dist/` includes:
- Prerendered EN (`/`) and ZH-CN (`/zh/`) HTML pages + `404.html`
- Clean Markdown mirrors (`*.md`) and `llms.txt` / `llms-full.txt`
- `sitemap.xml`, `robots.txt`, `data/benchmarks.json`, `data/site.json`, `CNAME`, `.well-known/security.txt`
