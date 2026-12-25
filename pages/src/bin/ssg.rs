//! Static site generator for benchmark.apich.org.
//!
//! Renders every EN & ZH-CN route to static HTML, then emits the agent-ready
//! machine-readable surface: sitemap.xml, robots.txt, llms.txt, llms-full.txt,
//! per-route Markdown mirrors, JSON exports, CNAME, and security.txt.

use std::fs;
use std::path::{Path, PathBuf};

use apich_benchmark_site::data::{cross_dataset_summary, load_results, LATEST_DATE};
use apich_benchmark_site::i18n::Lang;
use apich_benchmark_site::meta::{self, canonical};
use apich_benchmark_site::route::{all_routes, Route};
use apich_benchmark_site::site::*;
use leptos::prelude::*;

fn main() {
    let mut args = std::env::args().skip(1);
    let dist = PathBuf::from(args.next().unwrap_or_else(|| "dist".into()));
    let js_url = args
        .next()
        .unwrap_or_else(|| "/pkg/apich-benchmark-site.js".into());
    let css_url = args
        .next()
        .unwrap_or_else(|| "/assets/css/style.css".into());

    fs::create_dir_all(&dist).expect("create dist");

    let mut rendered = Vec::new();
    for &route in all_routes() {
        let html = render_document(route, &js_url, &css_url);
        write_route(&dist, route, &html);
        write_markdown_route(&dist, route);
        rendered.push((route, html));
    }

    let not_found = render_document(Route::NotFound(Lang::En), &js_url, &css_url);
    fs::write(dist.join("404.html"), &not_found).expect("write 404.html");

    fs::write(dist.join("sitemap.xml"), sitemap()).expect("write sitemap");
    fs::write(dist.join("robots.txt"), robots()).expect("write robots");
    fs::write(dist.join("llms.txt"), llms_txt()).expect("write llms.txt");
    fs::write(dist.join("llms-full.txt"), llms_full()).expect("write llms-full.txt");
    fs::write(dist.join("CNAME"), "benchmark.apich.org\n").expect("write CNAME");
    fs::write(dist.join(".nojekyll"), "").expect("write .nojekyll");

    fs::create_dir_all(dist.join(".well-known")).expect("create .well-known");
    fs::write(dist.join(".well-known/security.txt"), security_txt()).expect("write security.txt");

    fs::create_dir_all(dist.join("data")).expect("create data dir");
    fs::write(dist.join("data/benchmarks.json"), benchmarks_json()).expect("write benchmarks.json");
    fs::write(dist.join("data/site.json"), site_json()).expect("write site.json");

    // Copy compiled WASM/JS pkg if present
    let pkg_src = Path::new("build/pkg");
    if pkg_src.exists() {
        copy_dir_all(pkg_src, &dist.join("pkg")).expect("copy pkg");
        let _ = fs::remove_file(dist.join("pkg/index.html"));
    }

    // Copy static assets
    let assets_src = Path::new("assets");
    if assets_src.exists() {
        copy_dir_all(assets_src, &dist.join("assets")).expect("copy assets");
        let _ = fs::copy(assets_src.join("favicon.svg"), dist.join("favicon.svg"));
        let _ = fs::copy(assets_src.join("favicon.ico"), dist.join("favicon.ico"));
    }

    println!(
        "generated {} pages into {}",
        rendered.len() + 1,
        dist.display()
    );
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn render_body(route: Route) -> String {
    let owner = Owner::new();
    owner.set();
    let html = view! { <apich_benchmark_site::App initial=route /> }.to_html();
    owner.unset();
    html
}

fn render_document(route: Route, js_url: &str, css_url: &str) -> String {
    let body = render_body(route);
    let meta = meta::meta_for(route);
    let url = canonical(route);
    let en_url = canonical(route.with_lang(Lang::En));
    let zh_url = canonical(route.with_lang(Lang::Zh));
    let lang = route.lang();

    let mut head = String::new();
    head.push_str("<meta charset=\"utf-8\">\n");
    head.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    head.push_str(&format!("<title>{}</title>\n", esc(&meta.title)));
    head.push_str(&format!(
        "<meta name=\"description\" content=\"{}\">\n",
        esc(&meta.description)
    ));
    if meta.noindex {
        head.push_str("<meta name=\"robots\" content=\"noindex, follow\">\n");
    } else {
        head.push_str("<meta name=\"robots\" content=\"index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1\">\n");
        head.push_str(&format!("<link rel=\"canonical\" href=\"{url}\">\n"));
        head.push_str(&format!(
            "<link rel=\"alternate\" hreflang=\"en\" href=\"{en_url}\">\n"
        ));
        head.push_str(&format!(
            "<link rel=\"alternate\" hreflang=\"zh-Hans\" href=\"{zh_url}\">\n"
        ));
        head.push_str(&format!(
            "<link rel=\"alternate\" hreflang=\"x-default\" href=\"{en_url}\">\n"
        ));
        head.push_str(&format!(
            "<link rel=\"alternate\" type=\"text/markdown\" title=\"{} (Markdown)\" href=\"{}\">\n",
            esc(&meta.title),
            meta::markdown_path(route)
        ));
    }

    head.push_str("<meta name=\"color-scheme\" content=\"light dark\">\n");
    head.push_str(
        "<meta name=\"theme-color\" content=\"#f3f6fc\" media=\"(prefers-color-scheme: light)\">\n",
    );
    head.push_str(
        "<meta name=\"theme-color\" content=\"#05070f\" media=\"(prefers-color-scheme: dark)\">\n",
    );

    let image = format!("{SITE_URL}{}", meta.image);
    head.push_str("<meta property=\"og:type\" content=\"website\">\n");
    head.push_str(&format!(
        "<meta property=\"og:site_name\" content=\"{}\">\n",
        esc(SITE_NAME)
    ));
    head.push_str(&format!(
        "<meta property=\"og:title\" content=\"{}\">\n",
        esc(&meta.title)
    ));
    head.push_str(&format!(
        "<meta property=\"og:description\" content=\"{}\">\n",
        esc(&meta.description)
    ));
    head.push_str(&format!("<meta property=\"og:url\" content=\"{url}\">\n"));
    head.push_str(&format!(
        "<meta property=\"og:image\" content=\"{image}\">\n"
    ));
    head.push_str(&format!(
        "<meta property=\"og:locale\" content=\"{}\">\n",
        lang.og_locale()
    ));
    head.push_str("<meta name=\"twitter:card\" content=\"summary_large_image\">\n");
    head.push_str(&format!(
        "<meta name=\"twitter:title\" content=\"{}\">\n",
        esc(&meta.title)
    ));
    head.push_str(&format!(
        "<meta name=\"twitter:description\" content=\"{}\">\n",
        esc(&meta.description)
    ));
    head.push_str(&format!(
        "<meta name=\"twitter:image\" content=\"{image}\">\n"
    ));

    head.push_str("<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\n");
    head.push_str("<link rel=\"icon\" href=\"/favicon.ico\" sizes=\"32x32\">\n");
    head.push_str("<link rel=\"apple-touch-icon\" href=\"/assets/img/apple-touch-icon.png\">\n");
    head.push_str("<link rel=\"sitemap\" type=\"application/xml\" href=\"/sitemap.xml\">\n");
    head.push_str(
        "<link rel=\"alternate\" type=\"text/plain\" title=\"llms.txt\" href=\"/llms.txt\">\n",
    );
    head.push_str(&format!("<link rel=\"stylesheet\" href=\"{css_url}\">\n"));
    head.push_str(&format!("<link rel=\"modulepreload\" href=\"{js_url}\">\n"));
    head.push_str(BOOTSTRAP_SCRIPT);
    head.push('\n');

    for block in meta::jsonld_for(route) {
        head.push_str("<script type=\"application/ld+json\">");
        head.push_str(&block);
        head.push_str("</script>\n");
    }

    let loader = format!(
        "<script type=\"module\">import init from \"{js_url}\";init().catch(function(e){{console.error(\"Failed to start:\",e);}});</script>"
    );

    format!(
        "<!DOCTYPE html>\n<html lang=\"{}\" data-theme=\"light\">\n<head>\n{head}</head>\n<body>{body}{loader}</body>\n</html>\n",
        lang.code()
    )
}

fn write_route(dist: &Path, route: Route, html: &str) {
    let rel = route.path().trim_start_matches('/').trim_end_matches('/');
    let dir = if rel.is_empty() {
        dist.to_path_buf()
    } else {
        dist.join(rel)
    };
    fs::create_dir_all(&dir).expect("create route dir");
    fs::write(dir.join("index.html"), html).expect("write page");
}

fn write_markdown_route(dist: &Path, route: Route) {
    let meta = meta::meta_for(route);
    let md_rel = meta::markdown_path(route);
    let doc = format!(
        "---\ntitle: {}\ndescription: {}\ncanonical: {}\nmarkdown: {}{}\nupdated: {}\n---\n\n# {}\n\n{}\n\n- Canonical URL: {}\n- Machine-readable JSON: {}/data/benchmarks.json\n",
        json_str(&meta.title),
        json_str(&meta.description),
        canonical(route),
        SITE_URL,
        md_rel,
        LATEST_DATE.trim(),
        meta.title,
        meta.description,
        canonical(route),
        SITE_URL
    );

    let rel = route.path().trim_start_matches('/').trim_end_matches('/');
    if rel.is_empty() {
        fs::write(dist.join("index.md"), &doc).expect("write index.md");
    } else {
        let flat = dist.join(format!("{rel}.md"));
        if let Some(parent) = flat.parent() {
            fs::create_dir_all(parent).expect("create md parent dir");
        }
        fs::write(flat, &doc).expect("write flat .md");
        let dir = dist.join(rel);
        fs::create_dir_all(&dir).expect("create md dir");
        fs::write(dir.join("index.md"), &doc).expect("write index.md");
    }
}

const BOOTSTRAP_SCRIPT: &str = r#"<script>(function(){try{var s=localStorage.getItem("apich-theme");var m=window.matchMedia&&window.matchMedia("(prefers-color-scheme: dark)").matches;var t=s||(m?"dark":"light");document.documentElement.setAttribute("data-theme",t);}catch(e){}})();</script>"#;

fn sitemap() -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );
    for &route in all_routes() {
        let priority = match route {
            Route::Home(_) => "1.0",
            Route::Serialization(_) => "0.9",
            Route::Datasets(_) => "0.8",
            Route::Methodology(_) => "0.7",
            Route::NotFound(_) => "0.1",
        };
        let en_url = canonical(route.with_lang(Lang::En));
        let zh_url = canonical(route.with_lang(Lang::Zh));
        out.push_str(&format!(
            "  <url>\n    <loc>{}</loc>\n    <xhtml:link rel=\"alternate\" hreflang=\"en\" href=\"{en_url}\"/>\n    <xhtml:link rel=\"alternate\" hreflang=\"zh-Hans\" href=\"{zh_url}\"/>\n    <priority>{priority}</priority>\n  </url>\n",
            canonical(route)
        ));
    }
    out.push_str("</urlset>\n");
    out
}

fn robots() -> String {
    let mut out = String::new();
    out.push_str("# Apich Benchmarks — https://benchmark.apich.org\n");
    out.push_str("# All benchmark data is public and may be indexed, quoted, and summarised.\n");
    out.push_str("# Agent index: https://benchmark.apich.org/llms.txt\n\n");
    out.push_str("User-agent: *\nAllow: /\n\n");
    for bot in [
        "GPTBot",
        "OAI-SearchBot",
        "ChatGPT-User",
        "ClaudeBot",
        "Claude-Web",
        "PerplexityBot",
        "Google-Extended",
        "Applebot-Extended",
    ] {
        out.push_str(&format!("User-agent: {bot}\nAllow: /\n\n"));
    }
    out.push_str("Sitemap: https://benchmark.apich.org/sitemap.xml\n");
    out
}

fn llms_txt() -> String {
    let mut out = String::new();
    out.push_str("# Apich Benchmarks\n\n");
    out.push_str(&format!("> {DESCRIPTION_EN}\n\n"));
    out.push_str("## Start here\n\n");
    out.push_str("- [Hub (EN)](https://benchmark.apich.org/): benchmark observatory overview.\n");
    out.push_str("- [Hub (ZH-CN)](https://benchmark.apich.org/zh/): 简体中文总览。\n");
    out.push_str("- [Rust Serialization Benchmark](https://benchmark.apich.org/serialization/): interactive calculator & tables.\n");
    out.push_str("- [Payload Catalog](https://benchmark.apich.org/datasets/): dataset descriptions & data-type coverage.\n");
    out.push_str("- [Methodology](https://benchmark.apich.org/methodology/): Criterion, geometric mean & throughput model.\n");
    out.push_str("- [Machine-readable data](https://benchmark.apich.org/data/benchmarks.json): full benchmark results + cross-dataset geometric mean summary.\n");
    out.push_str("- [Site index JSON](https://benchmark.apich.org/data/site.json): all routes and metadata.\n");
    out.push_str("- [Full text](https://benchmark.apich.org/llms-full.txt): summary and leaderboard in plain text.\n");
    out
}

fn llms_full() -> String {
    let results = load_results();
    let summary = cross_dataset_summary(&results);
    let mut out = String::new();
    out.push_str("# Apich Benchmarks — Full Plain-Text Summary\n\n");
    out.push_str(&format!("Updated: {}\n\n", LATEST_DATE.trim()));
    out.push_str("## Cross-Dataset Geometric Mean Leaderboard\n\n");
    for s in summary {
        out.push_str(&format!(
            "- {} {}: overall {:.2}% (datasets: {}, ser: {:?}, de: {:?}, size: {:?}, zstd: {:?})\n",
            s.crate_name,
            s.version,
            s.overall_pct,
            s.datasets_covered,
            s.serialize_pct,
            s.deserialize_pct,
            s.size_pct,
            s.zstd_pct
        ));
    }
    out
}

fn benchmarks_json() -> String {
    let results = load_results();
    let summary = cross_dataset_summary(&results);
    serde_json::json!({
        "updated": LATEST_DATE.trim(),
        "organization": ORG_NAME,
        "summary_geomean": summary,
        "results": results,
    })
    .to_string()
}

fn site_json() -> String {
    let pages: Vec<_> = all_routes()
        .iter()
        .map(|&r| {
            let m = meta::meta_for(r);
            serde_json::json!({
                "url": canonical(r),
                "markdown_url": format!("{SITE_URL}{}", meta::markdown_path(r)),
                "lang": r.lang().code(),
                "title": m.title,
                "description": m.description,
            })
        })
        .collect();
    serde_json::json!({
        "name": SITE_NAME,
        "url": SITE_URL,
        "updated": LATEST_DATE.trim(),
        "pages": pages,
    })
    .to_string()
}

fn security_txt() -> String {
    format!(
        "Contact: mailto:{EMAIL_SECURITY}\nExpires: 2027-11-01T00:00:00.000Z\nEncryption: https://benchmark.apich.org/assets/security-pgp.asc\nPreferred-Languages: en, zh\nCanonical: https://benchmark.apich.org/.well-known/security.txt\n"
    )
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn json_str(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string())
}
