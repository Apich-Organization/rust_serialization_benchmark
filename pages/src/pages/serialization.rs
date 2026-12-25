//! Interactive Rust Serialization Benchmark page (`/serialization/` and `/zh/serialization/`).

use crate::components::charts::{BarDatum, HorizontalBarChart, ParetoScatterChart};
use crate::components::ui::SectionHead;
use crate::data::{
    calc_throughput, cross_dataset_summary, dataset_message_meta, format_bytes, format_nanos,
    format_rate, load_config, load_results, Compression, Mode, LATEST_DATE,
};
use crate::i18n::Lang;
use leptos::prelude::*;
use schema::{Bench, Results};

fn best_nanos(b: Option<&Bench>) -> Option<f64> {
    match b? {
        Bench::Nanos(v) => v.iter().copied().reduce(f64::min),
        _ => None,
    }
}

fn best_bytes(b: Option<&Bench>) -> Option<u64> {
    match b? {
        Bench::Bytes(v) => v.iter().copied().min(),
        _ => None,
    }
}

fn fmt_cell_nanos(v: Option<&Bench>, min: f64, relative: bool) -> String {
    let Some(Bench::Nanos(vals)) = v else {
        return "†".to_string();
    };
    let Some(best) = vals.iter().copied().reduce(f64::min) else {
        return "†".to_string();
    };
    if relative {
        if best > 0.0 && min > 0.0 {
            format!("{:.1}%", (min / best) * 100.0)
        } else {
            "—".to_string()
        }
    } else {
        format_nanos(best)
    }
}

fn fmt_cell_bytes(v: Option<&Bench>, min: f64, relative: bool) -> String {
    let Some(Bench::Bytes(vals)) = v else {
        return "†".to_string();
    };
    let Some(best) = vals.iter().copied().min() else {
        return "†".to_string();
    };
    if relative {
        if best > 0 && min > 0.0 {
            format!("{:.1}%", (min / best as f64) * 100.0)
        } else {
            "—".to_string()
        }
    } else {
        format!("{best}")
    }
}

#[component]
pub fn SerializationPage(lang: Lang) -> impl IntoView {
    let results: Results = load_results();
    let config = load_config();
    let dataset_names: Vec<String> = results.datasets.keys().cloned().collect();
    let default_ds = if results.datasets.contains_key("mk48") {
        "mk48".to_string()
    } else {
        dataset_names.first().cloned().unwrap_or_default()
    };

    let selected_ds = RwSignal::new(default_ds);
    let bandwidth_tb = RwSignal::new(1.0_f64);
    let cpus = RwSignal::new(0.01_f64);
    let mode = RwSignal::new(Mode::Serialize);
    let use_none = RwSignal::new(true);
    let use_zlib = RwSignal::new(true);
    let use_zstd = RwSignal::new(true);
    let search = RwSignal::new(String::new());
    let show_relative = RwSignal::new(false);

    let summary_rows = cross_dataset_summary(&results);
    let summary_view = summary_rows
        .iter()
        .take(15)
        .map(|s| {
            let fmt_opt = |v: Option<f64>| {
                v.map(|x| format!("{x:.1}%"))
                    .unwrap_or_else(|| "—".to_string())
            };
            view! {
                <tr>
                    <td><strong>{s.crate_name.clone()}</strong>" "<span class="ver-tag">{s.version.clone()}</span></td>
                    <td class="num">{s.datasets_covered}</td>
                    <td class="num">{fmt_opt(s.serialize_pct)}</td>
                    <td class="num">{fmt_opt(s.deserialize_pct)}</td>
                    <td class="num">{fmt_opt(s.size_pct)}</td>
                    <td class="num">{fmt_opt(s.zstd_pct)}</td>
                    <td class="num"><strong>{format!("{:.1}%", s.overall_pct)}</strong></td>
                </tr>
            }
        })
        .collect_view();

    let results_for_calc = results.clone();
    let config_for_calc = config.clone();
    let calc_view = move || {
        let mut comps = Vec::new();
        if use_none.get() {
            comps.push(Compression::None);
        }
        if use_zlib.get() {
            comps.push(Compression::Zlib);
        }
        if use_zstd.get() {
            comps.push(Compression::Zstd);
        }
        if comps.is_empty() {
            comps.push(Compression::None);
        }
        let ds_name = selected_ds.get();
        let rows = calc_throughput(
            &results_for_calc,
            &config_for_calc,
            &ds_name,
            bandwidth_tb.get(),
            cpus.get(),
            &comps,
            mode.get(),
        );
        let q = search.get().to_lowercase();
        let filtered: Vec<_> = rows
            .into_iter()
            .filter(|r| {
                q.is_empty()
                    || r.feature.to_lowercase().contains(&q)
                    || r.crate_name.to_lowercase().contains(&q)
            })
            .collect();
        let (_, unit) = dataset_message_meta(&config_for_calc, &ds_name, lang);

        filtered
            .into_iter()
            .map(|r| {
                let pct = (r.relative * 100.0).clamp(0.0, 100.0);
                let comp_lbl = match lang {
                    Lang::En => r.compression.label(),
                    Lang::Zh => r.compression.label_zh(),
                };
                let limit_cls = match r.limit {
                    crate::data::Bottleneck::Cpu => "pill pill--cpu",
                    crate::data::Bottleneck::Bandwidth => "pill pill--bw",
                };
                view! {
                    <tr>
                        <td>
                            <div class="crate-cell">
                                <strong>{r.crate_name}</strong>
                                <span class="ver-tag">{r.version}</span>
                                {r.encoding.map(|e| view! { <span class="enc-tag">{e}</span> })}
                            </div>
                        </td>
                        <td><span class="pill">{comp_lbl}</span></td>
                        <td><span class=limit_cls>{r.limit.label(lang)}</span></td>
                        <td class="num">{format!("{} {unit}", format_rate(r.messages_per_second))}</td>
                        <td class="num">{format!("{:.1} MB/s", r.throughput_mb_s)}</td>
                        <td class="num">{format_bytes(r.wire_bytes)}</td>
                        <td class="bar-cell">
                            <div class="rel-bar">
                                <span class="rel-fill" style=format!("width:{pct:.1}%")></span>
                                <span class="rel-txt">{format!("{pct:.1}%")}</span>
                            </div>
                        </td>
                    </tr>
                }
            })
            .collect_view()
    };

    let results_for_charts = results.clone();
    let charts_view = move || {
        let ds_name = selected_ds.get();
        let Some(ds) = results_for_charts.datasets.get(&ds_name).cloned() else {
            return view! { <div></div> }.into_any();
        };

        let mut ser_items: Vec<(String, f64)> = ds
            .features
            .iter()
            .filter_map(|(name, f)| Some((name.clone(), best_nanos(f.benches.get("serialize"))?)))
            .collect();
        ser_items.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let ser_min = ser_items.first().map(|x| x.1).unwrap_or(1.0);
        let ser_bars: Vec<BarDatum> = ser_items
            .into_iter()
            .take(10)
            .map(|(label, ns)| BarDatum {
                label,
                value: ns,
                display: format_nanos(ns),
                pct: if ns > 0.0 {
                    (ser_min / ns) * 100.0
                } else {
                    0.0
                },
            })
            .collect();

        view! {
            <div class="charts-grid">
                <HorizontalBarChart
                    title=format!("{ds_name} — {}", lang.t("Fastest Serialize (Top 10)", "最快序列化（前 10）"))
                    subtitle=lang.t("Bar width = relative speed vs fastest (100%)", "柱长表示相对于最优值的速度比例（100% 为最快）").to_string()
                    items=ser_bars
                    accent="var(--accent)"
                />
                <ParetoScatterChart dataset_name=ds_name dataset=ds lang=lang />
            </div>
        }
        .into_any()
    };

    let results_for_table = results.clone();
    let config_for_table = config.clone();
    let raw_table_view = move || {
        let ds_name = selected_ds.get();
        let rel = show_relative.get();
        let q = search.get().to_lowercase();
        let Some(ds) = results_for_table.datasets.get(&ds_name) else {
            return view! { <tbody></tbody> }.into_any();
        };

        let col_min_nanos = |col: &str| -> f64 {
            ds.features
                .values()
                .filter_map(|f| best_nanos(f.benches.get(col)))
                .reduce(f64::min)
                .unwrap_or(0.0)
        };
        let col_min_bytes = |col: &str| -> f64 {
            ds.features
                .values()
                .filter_map(|f| best_bytes(f.benches.get(col)).map(|n| n as f64))
                .reduce(f64::min)
                .unwrap_or(0.0)
        };

        let min_ser = col_min_nanos("serialize");
        let min_de = col_min_nanos("deserialize");
        let min_borrow = col_min_nanos("borrow");
        let min_size = col_min_bytes("size");
        let min_zlib = col_min_bytes("zlib");
        let min_zstd = col_min_bytes("zstd");
        let min_zstd_t = col_min_nanos("zstd_time");

        let rows = ds
            .grouped_features(&config_for_table)
            .into_iter()
            .filter(|(fname, _)| q.is_empty() || fname.name.to_lowercase().contains(&q))
            .map(|(fname, feat)| {
                let pkg = results_for_table.features.get(fname.name);
                let cname = pkg.map(|p| p.crate_name.clone()).unwrap_or_else(|| fname.name.to_string());
                let ver = pkg.map(|p| p.version.clone()).unwrap_or_default();
                view! {
                    <tr>
                        <td>
                            <div class="crate-cell">
                                <strong>{cname}</strong>
                                <span class="ver-tag">{ver}</span>
                                {fname.common_encoding.map(|e| view! { <span class="enc-tag">{e}</span> })}
                            </div>
                        </td>
                        <td class="num">{fmt_cell_nanos(feat.benches.get("serialize"), min_ser, rel)}</td>
                        <td class="num">{fmt_cell_nanos(feat.benches.get("deserialize"), min_de, rel)}</td>
                        <td class="num">{fmt_cell_nanos(feat.benches.get("borrow"), min_borrow, rel)}</td>
                        <td class="num">{fmt_cell_bytes(feat.benches.get("size"), min_size, rel)}</td>
                        <td class="num">{fmt_cell_bytes(feat.benches.get("zlib"), min_zlib, rel)}</td>
                        <td class="num">{fmt_cell_bytes(feat.benches.get("zstd"), min_zstd, rel)}</td>
                        <td class="num">{fmt_cell_nanos(feat.benches.get("zstd_time"), min_zstd_t, rel)}</td>
                    </tr>
                }
            })
            .collect_view();

        view! { <tbody>{rows}</tbody> }.into_any()
    };

    let ds_tabs = dataset_names
        .iter()
        .map(|name| {
            let n1 = name.clone();
            let n2 = name.clone();
            let n3 = name.clone();
            view! {
                <button
                    type="button"
                    class="tab-btn"
                    class:active=move || selected_ds.get() == n1
                    on:click=move |_| selected_ds.set(n2.clone())
                >
                    {n3}
                </button>
            }
        })
        .collect_view();

    let rustc_info = results.rustc_info.clone();
    let cpu_info = results.cpu_info.clone().unwrap_or_default();

    view! {
        <section class="section page-top">
            <div class="page-wrap">
                <SectionHead
                    eyebrow=lang.t("Rust Serialization Benchmark", "Rust 序列化基准测试")
                    title=lang.t("Interactive throughput & format explorer", "交互式吞吐量测算与格式横向对比")
                    lead=lang.t(
                        "Model real-world bandwidth vs. CPU bottlenecks, inspect Pareto speed-vs-size trade-offs, and compare raw Criterion measurements.",
                        "模拟真实带宽与 CPU 瓶颈、查看速度与体积帕累托分布，并检索所有框架的 Criterion 原始测试数据。"
                    )
                />

                <div class="glass controls-card">
                    <div class="tabs-row" role="tablist" aria-label="Dataset selector">
                        {ds_tabs}
                    </div>

                    <div class="controls-grid">
                        <label class="ctrl">
                            <span>{lang.t("Bandwidth (TB / month)", "月带宽预算（TB/月）")}</span>
                            <input
                                type="number"
                                step="0.5"
                                min="0.01"
                                prop:value=move || bandwidth_tb.get().to_string()
                                on:input=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                        if v > 0.0 { bandwidth_tb.set(v); }
                                    }
                                }
                            />
                        </label>
                        <label class="ctrl">
                            <span>{lang.t("CPU cores", "可用 CPU 核数")}</span>
                            <input
                                type="number"
                                step="0.01"
                                min="0.001"
                                prop:value=move || cpus.get().to_string()
                                on:input=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                        if v > 0.0 { cpus.set(v); }
                                    }
                                }
                            />
                        </label>
                        <label class="ctrl">
                            <span>{lang.t("Operation mode", "操作模式")}</span>
                            <select
                                on:change=move |ev| mode.set(Mode::from_str(&event_target_value(&ev)))
                            >
                                {Mode::ALL.into_iter().map(|m| {
                                    view! { <option value=m.as_str() selected=move || mode.get() == m>{m.label(lang)}</option> }
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="ctrl">
                            <span>{lang.t("Filter crate", "筛选 Crate")}</span>
                            <input
                                type="search"
                                placeholder=lang.t("e.g. bincode, rkyv, json...", "例如 bincode、rkyv、json...")
                                prop:value=move || search.get()
                                on:input=move |ev| search.set(event_target_value(&ev))
                            />
                        </label>
                    </div>

                    <div class="comp-row">
                        <span class="comp-lbl">{lang.t("Compression codecs:", "启用压缩算法：")}</span>
                        <label class="chk">
                            <input type="checkbox" prop:checked=move || use_none.get() on:change=move |ev| use_none.set(event_target_checked(&ev)) />
                            <span>{lang.t("Uncompressed", "无压缩")}</span>
                        </label>
                        <label class="chk">
                            <input type="checkbox" prop:checked=move || use_zlib.get() on:change=move |ev| use_zlib.set(event_target_checked(&ev)) />
                            <span>"Zlib"</span>
                        </label>
                        <label class="chk">
                            <input type="checkbox" prop:checked=move || use_zstd.get() on:change=move |ev| use_zstd.set(event_target_checked(&ev)) />
                            <span>"Zstd"</span>
                        </label>
                        <span class="meta-stamp">{format!("{} {}", lang.t("Updated:", "更新于："), LATEST_DATE.trim())}</span>
                    </div>
                </div>

                {charts_view}

                <div class="glass table-wrap" style="margin-top:2rem">
                    <div class="table-head-row">
                        <h3>{lang.t("Effective Throughput Calculator", "有效吞吐量测算结果")}</h3>
                    </div>
                    <div class="table-scroll">
                        <table class="bench-table">
                            <thead>
                                <tr>
                                    <th>{lang.t("Crate", "Crate 库")}</th>
                                    <th>{lang.t("Codec", "压缩")}</th>
                                    <th>{lang.t("Bottleneck", "瓶颈")}</th>
                                    <th class="num">{lang.t("Throughput", "消息吞吐")}</th>
                                    <th class="num">{lang.t("Wire Rate", "线缆速率")}</th>
                                    <th class="num">{lang.t("Wire Size", "线缆体积")}</th>
                                    <th>{lang.t("Relative", "相对最优")}</th>
                                </tr>
                            </thead>
                            <tbody>{calc_view}</tbody>
                        </table>
                    </div>
                </div>

                <div class="glass table-wrap" style="margin-top:2rem">
                    <div class="table-head-row">
                        <h3>{lang.t("Dataset Measurements", "数据集详细指标")}</h3>
                        <button
                            type="button"
                            class="btn btn-ghost btn-sm"
                            on:click=move |_| show_relative.update(|v| *v = !*v)
                        >
                            {move || if show_relative.get() {
                                lang.t("Show raw values", "切换为原始数值")
                            } else {
                                lang.t("Show relative %", "切换为相对百分比")
                            }}
                        </button>
                    </div>
                    <div class="table-scroll">
                        <table class="bench-table">
                            <thead>
                                <tr>
                                    <th>{lang.t("Crate", "Crate 库")}</th>
                                    <th class="num">{lang.t("Serialize", "序列化")}</th>
                                    <th class="num">{lang.t("Deserialize", "反序列化")}</th>
                                    <th class="num">{lang.t("Borrow", "借用解码")}</th>
                                    <th class="num">{lang.t("Size (B)", "体积 (B)")}</th>
                                    <th class="num">{lang.t("Zlib (B)", "Zlib (B)")}</th>
                                    <th class="num">{lang.t("Zstd (B)", "Zstd (B)")}</th>
                                    <th class="num">{lang.t("Zstd Time", "Zstd 耗时")}</th>
                                </tr>
                            </thead>
                            {raw_table_view}
                        </table>
                    </div>
                </div>

                <div class="glass table-wrap" style="margin-top:2rem">
                    <div class="table-head-row">
                        <h3>{lang.t("Cross-Dataset Geometric Mean Leaderboard (Top 15)", "跨数据集几何平均综合榜（前 15）")}</h3>
                    </div>
                    <div class="table-scroll">
                        <table class="bench-table">
                            <thead>
                                <tr>
                                    <th>{lang.t("Crate", "Crate 库")}</th>
                                    <th class="num">{lang.t("Datasets", "数据集")}</th>
                                    <th class="num">{lang.t("GeoMean Ser", "几何均值 序列化")}</th>
                                    <th class="num">{lang.t("GeoMean De", "几何均值 反序列化")}</th>
                                    <th class="num">{lang.t("GeoMean Size", "几何均值 体积")}</th>
                                    <th class="num">{lang.t("GeoMean Zstd", "几何均值 Zstd")}</th>
                                    <th class="num">{lang.t("Overall", "综合得分")}</th>
                                </tr>
                            </thead>
                            <tbody>{summary_view}</tbody>
                        </table>
                    </div>
                </div>

                <details class="glass doc-card" style="margin-top:2rem">
                    <summary class="runtime-summary">{lang.t("Runtime & CPU Environment", "运行环境与硬件信息")}</summary>
                    <pre class="code-pre"><code>{rustc_info}</code></pre>
                    {(!cpu_info.is_empty()).then(|| view! { <pre class="code-pre" style="margin-top:1rem"><code>{cpu_info}</code></pre> })}
                </details>
            </div>
        </section>
    }
}
