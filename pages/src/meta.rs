//! SEO metadata, hreflang links, OpenGraph/Twitter cards, and JSON-LD.

use crate::i18n::Lang;
use crate::route::Route;
#[cfg(feature = "ssr")]
use crate::site::SITE_NAME;
use crate::site::{DESCRIPTION_EN, DESCRIPTION_ZH, SITE_URL};

pub struct PageMeta {
    pub title: String,
    pub description: String,
    pub image: &'static str,
    pub noindex: bool,
}

pub fn canonical(route: Route) -> String {
    format!("{SITE_URL}{}", route.path())
}

pub fn markdown_path(route: Route) -> String {
    let p = route.path();
    if p == "/" {
        "/index.md".to_string()
    } else {
        format!("{}.md", p.trim_end_matches('/'))
    }
}

pub fn meta_for(route: Route) -> PageMeta {
    match route {
        Route::Home(Lang::En) => PageMeta {
            title: "Apich Benchmarks — reproducible Rust & systems benchmarks".into(),
            description: DESCRIPTION_EN.into(),
            image: "/assets/img/og/og-default.jpg",
            noindex: false,
        },
        Route::Home(Lang::Zh) => PageMeta {
            title: "Apich Benchmarks — 可复现的 Rust 与系统性能基准平台".into(),
            description: DESCRIPTION_ZH.into(),
            image: "/assets/img/og/og-default.jpg",
            noindex: false,
        },
        Route::Serialization(Lang::En) => PageMeta {
            title: "Rust Serialization Benchmark — Apich Benchmarks".into(),
            description: "Interactive throughput calculator, Fleming–Wallace geometric mean rankings, and raw Criterion measurements across 28+ Rust serialization crates.".into(),
            image: "/assets/img/og/bincode.jpg",
            noindex: false,
        },
        Route::Serialization(Lang::Zh) => PageMeta {
            title: "Rust 序列化基准测试 — Apich Benchmarks".into(),
            description: "面向 28+ 款 Rust 序列化框架的交互式吞吐量测算、Fleming–Wallace 几何平均排名与 Criterion 原始耗时/压缩体积对比。".into(),
            image: "/assets/img/og/bincode.jpg",
            noindex: false,
        },
        Route::Datasets(Lang::En) => PageMeta {
            title: "Payload Catalog & Data Type Matrix — Apich Benchmarks".into(),
            description: "Detailed breakdown of log, mesh, minecraft_savedata, mk48, and telemetry benchmark payloads across UTF-8 strings, binary blobs, worst-case varints, and zero-copy views.".into(),
            image: "/assets/img/og/og-default.jpg",
            noindex: false,
        },
        Route::Datasets(Lang::Zh) => PageMeta {
            title: "测试数据集与类型覆盖矩阵 — Apich Benchmarks".into(),
            description: "详解 log、mesh、minecraft_savedata、mk48 与 telemetry 负载结构，覆盖 UTF-8 字符串、二进制块、极端 varint、稀疏 Option 与零拷贝视图。".into(),
            image: "/assets/img/og/og-default.jpg",
            noindex: false,
        },
        Route::Methodology(Lang::En) => PageMeta {
            title: "Benchmark Methodology & Statistical Model — Apich Benchmarks".into(),
            description: "How Apich Benchmarks measures serialize/deserialize/borrow latency, 95% confidence intervals, zstd/zlib compression throughput, and cross-dataset geometric means.".into(),
            image: "/assets/img/og/og-default.jpg",
            noindex: false,
        },
        Route::Methodology(Lang::Zh) => PageMeta {
            title: "评测方法与统计模型 — Apich Benchmarks".into(),
            description: "了解 Apich Benchmarks 如何测量序列化/反序列化/借用延迟、95% 置信区间、zstd/zlib 压缩吞吐与跨数据集几何平均分。".into(),
            image: "/assets/img/og/og-default.jpg",
            noindex: false,
        },
        Route::NotFound(Lang::En) => PageMeta {
            title: "Page not found — Apich Benchmarks".into(),
            description: "This benchmark route does not exist.".into(),
            image: "/assets/img/og/og-default.jpg",
            noindex: true,
        },
        Route::NotFound(Lang::Zh) => PageMeta {
            title: "页面未找到 — Apich Benchmarks".into(),
            description: "请求的基准测试页面不存在。".into(),
            image: "/assets/img/og/og-default.jpg",
            noindex: true,
        },
    }
}

#[cfg(feature = "hydrate")]
pub fn apply_client(document: &web_sys::Document, route: Route) {
    let meta = meta_for(route);
    document.set_title(&meta.title);

    let set = |selector: &str, value: &str| {
        if let Ok(Some(el)) = document.query_selector(selector) {
            let _ = el.set_attribute("content", value);
        }
    };
    let set_link = |selector: &str, value: &str| {
        if let Ok(Some(el)) = document.query_selector(selector) {
            let _ = el.set_attribute("href", value);
        }
    };

    set("meta[name=\"description\"]", &meta.description);
    set("meta[property=\"og:title\"]", &meta.title);
    set("meta[property=\"og:description\"]", &meta.description);
    set("meta[property=\"og:url\"]", &canonical(route));
    set("meta[name=\"twitter:title\"]", &meta.title);
    set("meta[name=\"twitter:description\"]", &meta.description);
    set_link("link[rel=\"canonical\"]", &canonical(route));
    set_link(
        "link[rel=\"alternate\"][type=\"text/markdown\"]",
        &markdown_path(route),
    );
}

#[cfg(feature = "ssr")]
pub fn jsonld_for(route: Route) -> Vec<String> {
    use serde_json::json;

    let meta = meta_for(route);
    let url = canonical(route);

    let org = json!({
        "@context": "https://schema.org",
        "@type": "Organization",
        "@id": "https://apich.org/#organization",
        "name": "Apich Organization",
        "url": "https://apich.org",
        "sameAs": [
            crate::site::GITHUB_ORG,
            crate::site::ORG_URL,
            crate::site::DOCS_SITE,
            crate::site::FORUM_SITE,
            crate::site::OPEN_COLLECTIVE
        ]
    });

    let website = json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "@id": "https://benchmark.apich.org/#website",
        "url": SITE_URL,
        "name": SITE_NAME,
        "description": DESCRIPTION_EN,
        "publisher": { "@id": "https://apich.org/#organization" },
        "inLanguage": ["en", "zh-Hans"]
    });

    let mut blocks = vec![org.to_string(), website.to_string()];

    if matches!(route, Route::Serialization(_) | Route::Datasets(_)) {
        blocks.push(
            json!({
                "@context": "https://schema.org",
                "@type": "Dataset",
                "name": meta.title,
                "description": meta.description,
                "url": url,
                "license": "https://opensource.org/licenses/MIT",
                "creator": { "@id": "https://apich.org/#organization" },
                "distribution": {
                    "@type": "DataDownload",
                    "encodingFormat": "application/json",
                    "contentUrl": "https://benchmark.apich.org/data/benchmarks.json"
                }
            })
            .to_string(),
        );
    }

    blocks
        .into_iter()
        .map(|s| s.replace("</", "<\\/"))
        .collect()
}
