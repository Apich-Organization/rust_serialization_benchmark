//! Apich Benchmarks Hub homepage (`/` and `/zh/`).

use crate::components::charts::{top_geomean_bars, HorizontalBarChart};
use crate::components::ui::{Icon, SectionHead};
use crate::data::{cross_dataset_summary, load_results, LATEST_DATE};
use crate::i18n::Lang;
use crate::route::Route;
use crate::site::GITHUB_REPO;
use leptos::prelude::*;

#[component]
pub fn HomePage(lang: Lang) -> impl IntoView {
    let results = load_results();
    let summary = cross_dataset_summary(&results);
    let crate_count = results.features.len();
    let dataset_count = results.datasets.len();
    let top_bars = top_geomean_bars(&summary, 8);

    view! {
        <section class="hero">
            <div class="page-wrap hero-grid">
                <div class="hero-copy">
                    <p class="eyebrow">
                        {lang.t(
                            "Apich Organization · Reproducible Benchmarks",
                            "Apich Organization · 可复现性能基准"
                        )}
                    </p>
                    <h1>
                        {lang.t("Measured performance, ", "用真实数据说话的")}
                        <em>{lang.t("not guesses.", "系统性能基准。")}</em>
                    </h1>
                    <p class="hero-lead">
                        {lang.t(
                            "benchmark.apich.org is Apich Organization's public benchmark hub. Today it hosts the modernized Rust Serialization Benchmark across 28+ crates, with interactive CPU/bandwidth throughput modeling and cross-dataset geometric means.",
                            "benchmark.apich.org 是 Apich Organization 的公开基准测试平台。当前上线现代化重构后的 Rust 序列化基准套件，覆盖 28+ 款框架，提供交互式 CPU/带宽吞吐测算与跨数据集几何平均排名。"
                        )}
                    </p>
                    <div class="hero-actions">
                        <a class="btn btn-primary btn-lg" href=Route::Serialization(lang).path()>
                            {lang.t("Open Serialization Suite", "进入序列化基准测试")}
                            <Icon name="arrow-right" />
                        </a>
                        <a class="btn btn-ghost btn-lg" href=Route::Datasets(lang).path()>
                            <Icon name="database" />
                            {lang.t("Inspect Payloads", "查看测试数据集")}
                        </a>
                    </div>
                    <div class="hero-meta">
                        <span><strong>{crate_count}</strong>{lang.t(" crates", " 款框架")}</span>
                        <span><strong>{dataset_count}</strong>{lang.t(" datasets", " 组数据集")}</span>
                        <span><strong>{LATEST_DATE.trim()}</strong>{lang.t(" updated", " 更新")}</span>
                    </div>
                </div>

                <div class="hero-card glass">
                    <HorizontalBarChart
                        title=lang.t("Cross-Dataset Geometric Mean (Top 8)", "跨数据集几何平均综合得分（前 8）").to_string()
                        subtitle=lang.t("Fleming–Wallace geometric mean across serialize, deserialize, size & zstd", "综合序列化、反序列化、线缆体积与 Zstd 压缩后的几何平均得分").to_string()
                        items=top_bars
                        accent="var(--brand)"
                    />
                </div>
            </div>
        </section>

        <section class="section">
            <div class="page-wrap">
                <SectionHead
                    eyebrow=lang.t("Suites", "基准套件")
                    title=lang.t("Active & upcoming benchmark suites", "已上线与规划中的基准套件")
                    lead=lang.t(
                        "Designed to grow into a unified performance observatory across Apich's serialization, scientific computing, runtime, and compiler projects.",
                        "平台采用可扩展架构，未来将持续接入 Apich 旗下的科学计算、异步运行时与编译器安全基准套件。"
                    )
                />

                <div class="grid grid-2">
                    <a class="glass card-lift suite-card suite-card--active" href=Route::Serialization(lang).path()>
                        <div class="suite-top">
                            <span class="badge badge--live">{lang.t("Live", "已上线")}</span>
                            <span class="mono">{format!("{crate_count} crates · {dataset_count} datasets")}</span>
                        </div>
                        <h3>{lang.t("Rust Serialization Benchmark", "Rust 序列化基准测试")}</h3>
                        <p>
                            {lang.t(
                                "Compare serde, rkyv, bincode-next, bitcode, protobuf, capnp, flatbuffers, and 20+ other crates with live bandwidth/CPU bottleneck simulation.",
                                "横向对比 serde、rkyv、bincode-next、bitcode、protobuf、capnp、flatbuffers 等 28+ 款框架，支持实时带宽/CPU 瓶颈模拟。"
                            )}
                        </p>
                        <span class="card-cta">
                            {lang.t("Explore results & calculator", "查看结果与吞吐测算器")}
                            <Icon name="arrow-right" class="icon-xs" />
                        </span>
                    </a>

                    <div class="glass suite-card suite-card--planned">
                        <div class="suite-top">
                            <span class="badge">{lang.t("Planned", "规划中")}</span>
                            <span class="mono">"rssn · dtact · ensia"</span>
                        </div>
                        <h3>{lang.t("Compute, Runtime & Compiler Suites", "科学计算、运行时与编译器套件")}</h3>
                        <p>
                            {lang.t(
                                "Upcoming suites for RSSN symbolic/SIMD kernels, dtact stackful coroutine deflection, and ensia obfuscation overhead/resilience.",
                                "后续将陆续接入 RSSN 符号与 SIMD 内核、dtact 有栈协程调度以及 ensia 混淆开销与抗分析强度基准。"
                            )}
                        </p>
                        <a class="card-cta" href=GITHUB_REPO target="_blank" rel="noopener noreferrer">
                            {lang.t("Follow progress on GitHub", "在 GitHub 关注进展")}
                            <Icon name="arrow-up-right" class="icon-xs" />
                        </a>
                    </div>
                </div>
            </div>
        </section>
    }
}
