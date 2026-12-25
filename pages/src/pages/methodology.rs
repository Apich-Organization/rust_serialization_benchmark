//! Methodology & reproduction page (`/methodology/` and `/zh/methodology/`).

use crate::components::ui::SectionHead;
use crate::i18n::Lang;
use leptos::prelude::*;

#[component]
pub fn MethodologyPage(lang: Lang) -> impl IntoView {
    view! {
        <section class="section page-top">
            <div class="page-wrap">
                <SectionHead
                    eyebrow=lang.t("Methodology", "评测方法")
                    title=lang.t("Statistical rigor & reproduction", "统计学严谨性与本地复现")
                    lead=lang.t(
                        "Every number on Apich Benchmarks comes from deterministic seeds, Criterion.rs sampling, and automated parsing into versioned JSON.",
                        "Apich Benchmarks 上的每一项数据均来自确定性随机种子、Criterion.rs 统计采样以及自动解析的版本化 JSON。"
                    )
                />

                <div class="grid grid-2">
                    <article class="glass doc-card">
                        <h3>{lang.t("1. Criterion Sampling & Confidence Intervals", "1. Criterion 采样与置信区间")}</h3>
                        <p>
                            {lang.t(
                                "Time benchmarks run with Criterion.rs and target-cpu=native. The parser records the point estimate alongside the lower and upper 95% confidence interval bounds.",
                                "耗时基准使用 Criterion.rs 并在 target-cpu=native 下运行。解析器同时记录点估计值与 95% 置信区间上下界。"
                            )}
                        </p>
                    </article>
                    <article class="glass doc-card">
                        <h3>{lang.t("2. Fleming–Wallace Geometric Mean", "2. Fleming–Wallace 几何平均")}</h3>
                        <p>
                            {lang.t(
                                "Cross-dataset scores normalize each crate against the best result in each dataset (100% = fastest or smallest) and aggregate via the geometric mean, which is invariant to the choice of baseline.",
                                "跨数据集综合得分将每个数据集内最优结果设为 100%，再通过几何平均聚合（满足基准无关性），避免单一极端数据集扭曲排名。"
                            )}
                        </p>
                    </article>
                    <article class="glass doc-card">
                        <h3>{lang.t("3. Throughput & Bottleneck Model", "3. 吞吐量与瓶颈模型")}</h3>
                        <p>
                            {lang.t(
                                "For a given monthly bandwidth budget (TB/month) and CPU core allocation, effective throughput is min(bandwidth_limit, cpu_limit), factoring in both wire size and compression/decompression CPU cost.",
                                "在给定的月带宽预算（TB/月）与 CPU 核数配额下，实际吞吐取 min(带宽上限, CPU 上限)，并将压缩/解压缩 CPU 开销计入总耗时。"
                            )}
                        </p>
                    </article>
                    <article class="glass doc-card">
                        <h3>{lang.t("4. Zero-Copy Semantics", "4. 零拷贝语义区分")}</h3>
                        <p>
                            {lang.t(
                                "Zero-copy crates (rkyv, flatbuffers, capnp) are benchmarked separately on Access (root validation/cast), Read (field traversal), and Update (in-place mutation). Unchecked paths are explicitly labeled.",
                                "零拷贝框架（rkyv、flatbuffers、capnp）单独测量访问（根校验/转换）、读取（字段遍历）与原位更新耗时，未校验路径均明确标注。"
                            )}
                        </p>
                    </article>
                </div>

                <div class="glass doc-card" style="margin-top:2rem">
                    <h3>{lang.t("Reproduce Locally", "本地复现命令")}</h3>
                    <pre class="code-pre"><code>"cargo test -p schema -p parser -p formatter
cargo test --test strict_roundtrip
cargo check --benches
cargo run --locked -p bencher"</code></pre>
                </div>
            </div>
        </section>
    }
}
