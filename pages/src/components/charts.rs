//! Pure Leptos inline SVG charts (SSG-rendered + reactive on client).

use crate::data::format_bytes;
use crate::i18n::Lang;
use leptos::prelude::*;
use schema::stats::AggregateCrateScore;
use schema::{Bench, Dataset};

#[derive(Clone, Debug)]
pub struct BarDatum {
    pub label: String,
    pub value: f64,
    pub display: String,
    pub pct: f64,
}

/// Horizontal SVG bar chart for top crates on a given metric.
#[component]
pub fn HorizontalBarChart(
    title: String,
    subtitle: String,
    items: Vec<BarDatum>,
    accent: &'static str,
) -> impl IntoView {
    let row_h = 28.0_f64;
    let pad_top = 12.0_f64;
    let left_w = 132.0_f64;
    let bar_max_w = 270.0_f64;
    let right_w = 88.0_f64;
    let svg_w = left_w + bar_max_w + right_w;
    let svg_h = pad_top + (items.len().max(1) as f64) * row_h + 8.0;

    let bars = items
        .into_iter()
        .enumerate()
        .map(|(i, item)| {
            let y = pad_top + (i as f64) * row_h;
            let w = (item.pct.clamp(0.0, 100.0) / 100.0) * bar_max_w;
            let bar_w = w.max(4.0);
            view! {
                <g class="svg-bar-row">
                    <text
                        x=(left_w - 10.0).to_string()
                        y=(y + 15.0).to_string()
                        text-anchor="end"
                        class="svg-label"
                    >
                        {item.label}
                    </text>
                    <rect
                        x=left_w.to_string()
                        y=(y + 4.0).to_string()
                        width=bar_max_w.to_string()
                        height="16"
                        rx="5"
                        class="svg-track"
                    />
                    <rect
                        x=left_w.to_string()
                        y=(y + 4.0).to_string()
                        width=bar_w.to_string()
                        height="16"
                        rx="5"
                        fill=accent
                    />
                    <text
                        x=(left_w + bar_max_w + 10.0).to_string()
                        y=(y + 15.0).to_string()
                        class="svg-val"
                    >
                        {item.display}
                    </text>
                </g>
            }
        })
        .collect_view();

    view! {
        <div class="glass chart-card">
            <div class="chart-head">
                <h3>{title}</h3>
                <p class="chart-sub">{subtitle}</p>
            </div>
            <svg
                class="chart-svg"
                viewBox=format!("0 0 {svg_w} {svg_h}")
                role="img"
                aria-label="Benchmark comparison bar chart"
            >
                {bars}
            </svg>
        </div>
    }
}

/// Pareto scatter plot: Serialize time (log X) vs. Wire size (log Y).
#[component]
pub fn ParetoScatterChart(dataset_name: String, dataset: Dataset, lang: Lang) -> impl IntoView {
    struct Pt {
        name: String,
        ser_ns: f64,
        size: u64,
    }

    let pts: Vec<Pt> = dataset
        .features
        .iter()
        .filter_map(|(name, feat)| {
            let ser = match feat.benches.get("serialize")? {
                Bench::Nanos(v) => v.iter().copied().reduce(f64::min)?,
                _ => return None,
            };
            let size = match feat.benches.get("size")? {
                Bench::Bytes(v) => v.iter().copied().min()?,
                _ => return None,
            };
            if ser > 0.0 && size > 0 {
                Some(Pt {
                    name: name.clone(),
                    ser_ns: ser,
                    size,
                })
            } else {
                None
            }
        })
        .collect();

    let min_x = pts
        .iter()
        .map(|p| p.ser_ns.ln())
        .fold(f64::INFINITY, f64::min);
    let max_x = pts
        .iter()
        .map(|p| p.ser_ns.ln())
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = pts
        .iter()
        .map(|p| (p.size as f64).ln())
        .fold(f64::INFINITY, f64::min);
    let max_y = pts
        .iter()
        .map(|p| (p.size as f64).ln())
        .fold(f64::NEG_INFINITY, f64::max);

    let span_x = (max_x - min_x).max(0.1);
    let span_y = (max_y - min_y).max(0.1);

    let pad_l = 56.0;
    let pad_r = 24.0;
    let pad_t = 20.0;
    let pad_b = 36.0;
    let w = 520.0;
    let h = 270.0;
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;

    let dots = pts
        .iter()
        .map(|p| {
            let nx = (p.ser_ns.ln() - min_x) / span_x;
            let ny = ( (p.size as f64).ln() - min_y) / span_y;
            let cx = pad_l + nx * plot_w;
            let cy = pad_t + plot_h - ny * plot_h;
            let tip = format!("{}: {} / {}", p.name, crate::data::format_nanos(p.ser_ns), format_bytes(p.size));
            view! {
                <g class="scatter-pt">
                    <circle cx=format!("{cx:.1}") cy=format!("{cy:.1}") r="5" class="scatter-dot">
                        <title>{tip}</title>
                    </circle>
                    <text x=format!("{:.1}", cx + 7.0) y=format!("{:.1}", cy + 3.0) class="scatter-lbl">
                        {p.name.clone()}
                    </text>
                </g>
            }
        })
        .collect_view();

    view! {
        <div class="glass chart-card chart-card--wide">
            <div class="chart-head">
                <h3>{format!("{} — {}", dataset_name, lang.t("Speed vs. Wire Size (Pareto)", "速度与线缆体积帕累托分布"))}</h3>
                <p class="chart-sub">{lang.t("Bottom-left is faster and smaller (log-log scale). Hover points for exact metrics.", "越靠左下角越快且体积越小（双对数坐标），悬停节点查看精确指标。")}</p>
            </div>
            <svg class="chart-svg" viewBox=format!("0 0 {w} {h}") role="img" aria-label="Pareto speed vs size scatter plot">
                <line x1=pad_l.to_string() y1=pad_t.to_string() x2=pad_l.to_string() y2=(pad_t + plot_h).to_string() class="svg-axis" />
                <line x1=pad_l.to_string() y1=(pad_t + plot_h).to_string() x2=(pad_l + plot_w).to_string() y2=(pad_t + plot_h).to_string() class="svg-axis" />
                <text x=(pad_l + plot_w / 2.0).to_string() y=(h - 6.0).to_string() text-anchor="middle" class="svg-axis-lbl">
                    {lang.t("← Faster Serialize Time (log) →", "← 更快的序列化耗时（对数） →")}
                </text>
                <text x="16" y=(pad_t + plot_h / 2.0).to_string() text-anchor="middle" transform=format!("rotate(-90 16 {})", pad_t + plot_h / 2.0) class="svg-axis-lbl">
                    {lang.t("Smaller Size (log)", "更小体积（对数）")}
                </text>
                {dots}
            </svg>
        </div>
    }
}

/// Top geometric-mean leaderboard bars.
pub fn top_geomean_bars(scores: &[AggregateCrateScore], limit: usize) -> Vec<BarDatum> {
    scores
        .iter()
        .take(limit)
        .map(|s| BarDatum {
            label: s.crate_name.clone(),
            value: s.overall_pct,
            display: format!("{:.1}%", s.overall_pct),
            pct: s.overall_pct,
        })
        .collect()
}
