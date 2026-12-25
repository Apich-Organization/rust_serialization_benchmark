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

    let span_x_raw = (max_x - min_x).max(0.1);
    let span_y_raw = (max_y - min_y).max(0.1);

    // Add 10% domain padding so points never sit directly on axis lines.
    let x_lo = min_x - span_x_raw * 0.08;
    let x_hi = max_x + span_x_raw * 0.10;
    let y_lo = min_y - span_y_raw * 0.12;
    let y_hi = max_y + span_y_raw * 0.10;
    let span_x = (x_hi - x_lo).max(0.1);
    let span_y = (y_hi - y_lo).max(0.1);

    let pad_l = 66.0;
    let pad_r = 22.0;
    let pad_t = 22.0;
    let pad_b = 46.0;
    let w = 600.0;
    let h = 360.0;
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;

    struct PlacedPt {
        name: String,
        ser_ns: f64,
        size: u64,
        cx: f64,
        cy: f64,
        is_pareto: bool,
    }

    let mut placed_pts: Vec<PlacedPt> = pts
        .iter()
        .map(|p| {
            let nx = (p.ser_ns.ln() - x_lo) / span_x;
            let ny = ((p.size as f64).ln() - y_lo) / span_y;
            let is_pareto = !pts.iter().any(|other| {
                other.ser_ns <= p.ser_ns
                    && other.size <= p.size
                    && (other.ser_ns < p.ser_ns || other.size < p.size)
            });
            PlacedPt {
                name: p.name.clone(),
                ser_ns: p.ser_ns,
                size: p.size,
                cx: pad_l + nx * plot_w,
                cy: pad_t + plot_h - ny * plot_h,
                is_pareto,
            }
        })
        .collect();

    // Build step-function Pareto frontier sorted by serialize time ascending.
    let mut frontier: Vec<(f64, f64, f64)> = placed_pts
        .iter()
        .filter(|p| p.is_pareto)
        .map(|p| (p.ser_ns, p.cx, p.cy))
        .collect();
    frontier.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut step_pts: Vec<(f64, f64)> = Vec::new();
    if let Some(&(_, fx, fy)) = frontier.first() {
        step_pts.push((fx, pad_t));
        step_pts.push((fx, fy));
        let mut prev_y = fy;
        for &(_, cx, cy) in frontier.iter().skip(1) {
            step_pts.push((cx, prev_y));
            step_pts.push((cx, cy));
            prev_y = cy;
        }
        step_pts.push((pad_l + plot_w, prev_y));
    }

    let frontier_points: String = step_pts
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");

    let mut area_pts = step_pts.clone();
    if !area_pts.is_empty() {
        area_pts.push((pad_l + plot_w, pad_t));
    }
    let area_points: String = area_pts
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");

    // Build 4 log-spaced X & Y gridlines + tick labels.
    let x_ticks = (0..4)
        .map(|i| {
            let t = i as f64 / 3.0;
            let val = (x_lo + t * span_x).exp();
            let x = pad_l + t * plot_w;
            view! {
                <line x1=format!("{x:.1}") y1=pad_t.to_string() x2=format!("{x:.1}") y2=(pad_t + plot_h).to_string() class="svg-grid" />
                <text x=format!("{x:.1}") y=(pad_t + plot_h + 14.0).to_string() text-anchor="middle" class="svg-tick">
                    {crate::data::format_nanos(val)}
                </text>
            }
        })
        .collect_view();

    let y_ticks = (0..4)
        .map(|i| {
            let t = i as f64 / 3.0;
            let val = (y_lo + t * span_y).exp().round() as u64;
            let y = pad_t + plot_h - t * plot_h;
            view! {
                <line x1=pad_l.to_string() y1=format!("{y:.1}") x2=(pad_l + plot_w).to_string() y2=format!("{y:.1}") class="svg-grid" />
                <text x=(pad_l - 6.0).to_string() y=format!("{:.1}", y + 3.0) text-anchor="end" class="svg-tick">
                    {format_bytes(val)}
                </text>
            }
        })
        .collect_view();

    // Place Pareto labels first, then remaining points sorted left-to-right.
    placed_pts.sort_by(|a, b| {
        b.is_pareto
            .cmp(&a.is_pareto)
            .then_with(|| a.cx.partial_cmp(&b.cx).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.cy.partial_cmp(&b.cy).unwrap_or(std::cmp::Ordering::Equal))
    });

    #[derive(Clone, Copy)]
    struct Rect {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
    }

    impl Rect {
        fn overlaps(&self, o: &Rect) -> bool {
            self.x0 < o.x1 && self.x1 > o.x0 && self.y0 < o.y1 && self.y1 > o.y0
        }
    }

    let mut boxes: Vec<Rect> = Vec::new();
    let dot_centers: Vec<(f64, f64)> = placed_pts.iter().map(|p| (p.cx, p.cy)).collect();

    let dots = placed_pts
        .iter()
        .map(|p| {
            let lw = p.name.len() as f64 * 5.6 + 8.0;

            let candidates: [(f64, f64, &str); 18] = [
                (8.0, 3.0, "start"),
                (-8.0, 3.0, "end"),
                (0.0, -9.0, "middle"),
                (0.0, 15.0, "middle"),
                (7.0, -9.0, "start"),
                (7.0, 14.0, "start"),
                (-7.0, -9.0, "end"),
                (-7.0, 14.0, "end"),
                (18.0, -13.0, "start"),
                (18.0, 17.0, "start"),
                (-18.0, -13.0, "end"),
                (-18.0, 17.0, "end"),
                (0.0, -22.0, "middle"),
                (0.0, 27.0, "middle"),
                (28.0, 3.0, "start"),
                (-28.0, 3.0, "end"),
                (24.0, -21.0, "start"),
                (-24.0, 23.0, "end"),
            ];

            let mut chosen: Option<(f64, f64, &'static str, Rect)> = None;
            for (dx, dy, anchor) in candidates {
                let tx = p.cx + dx;
                let ty = p.cy + dy;
                let x0 = match anchor {
                    "start" => tx,
                    "end" => tx - lw,
                    _ => tx - lw * 0.5,
                };
                let rect = Rect {
                    x0,
                    y0: ty - 9.5,
                    x1: x0 + lw,
                    y1: ty + 3.0,
                };
                // Strictly clamp inside plot area so labels never cross axes or overflow SVG.
                if rect.x0 < pad_l + 4.0
                    || rect.x1 > pad_l + plot_w - 4.0
                    || rect.y0 < pad_t + 4.0
                    || rect.y1 > pad_t + plot_h - 4.0
                {
                    continue;
                }
                let hits_box = boxes.iter().any(|b| rect.overlaps(b));
                let hits_dot = dot_centers.iter().any(|&(dcx, dcy)| {
                    ((dcx - p.cx).abs() > 0.1 || (dcy - p.cy).abs() > 0.1)
                        && dcx >= rect.x0 - 4.0
                        && dcx <= rect.x1 + 4.0
                        && dcy >= rect.y0 - 4.0
                        && dcy <= rect.y1 + 4.0
                });
                if !hits_box && !hits_dot {
                    chosen = Some((tx, ty, anchor, rect));
                    break;
                }
            }

            let base_lbl = if p.is_pareto {
                "scatter-lbl scatter-lbl--pareto"
            } else {
                "scatter-lbl"
            };
            let (tx, ty, anchor, lbl_cls, show_leader) =
                if let Some((tx, ty, anchor, rect)) = chosen {
                    boxes.push(rect);
                    let dist = ((tx - p.cx).powi(2) + (ty - p.cy).powi(2)).sqrt();
                    (tx, ty, anchor, base_lbl, dist > 15.0)
                } else {
                    (
                        p.cx.min(pad_l + plot_w - lw - 4.0),
                        (p.cy - 8.0).max(pad_t + 12.0),
                        "start",
                        "scatter-lbl scatter-lbl--hover",
                        false,
                    )
                };

            let tip = format!(
                "{}: {} / {}",
                p.name,
                crate::data::format_nanos(p.ser_ns),
                format_bytes(p.size)
            );
            let dot_cls = if p.is_pareto {
                "scatter-dot scatter-dot--pareto"
            } else {
                "scatter-dot"
            };
            let r = if p.is_pareto { "5.4" } else { "4.0" };

            view! {
                <g class="scatter-pt">
                    {show_leader.then(|| view! {
                        <line
                            x1=format!("{:.1}", p.cx)
                            y1=format!("{:.1}", p.cy)
                            x2=format!("{tx:.1}")
                            y2=format!("{:.1}", ty - 3.0)
                            class="scatter-leader"
                        />
                    })}
                    <circle cx=format!("{:.1}", p.cx) cy=format!("{:.1}", p.cy) r=r class=dot_cls>
                        <title>{tip}</title>
                    </circle>
                    <text
                        x=format!("{tx:.1}")
                        y=format!("{ty:.1}")
                        text-anchor=anchor
                        class=lbl_cls
                    >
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
                <p class="chart-sub">{lang.t("Bottom-left is faster and smaller (log-log scale). Hover any dot for exact values.", "越靠左下角越快且体积越小（双对数坐标），悬停节点查看精确数值。")}</p>
                <div class="chart-legend">
                    <span class="legend-item">
                        <span class="legend-dot legend-dot--pareto"></span>
                        {lang.t("Pareto-optimal frontier", "帕累托最优前沿")}
                    </span>
                    <span class="legend-item">
                        <span class="legend-dot legend-dot--other"></span>
                        {lang.t("Other crates", "其他框架")}
                    </span>
                </div>
            </div>
            <svg class="chart-svg" viewBox=format!("0 0 {w} {h}") role="img" aria-label="Pareto speed vs size scatter plot">
                {x_ticks}
                {y_ticks}
                {(!area_points.is_empty()).then(|| view! {
                    <polygon points=area_points class="scatter-pareto-area" />
                })}
                {(!frontier_points.is_empty()).then(|| view! {
                    <polyline points=frontier_points fill="none" class="scatter-pareto-step" />
                })}
                <line x1=pad_l.to_string() y1=pad_t.to_string() x2=pad_l.to_string() y2=(pad_t + plot_h).to_string() class="svg-axis" />
                <line x1=pad_l.to_string() y1=(pad_t + plot_h).to_string() x2=(pad_l + plot_w).to_string() y2=(pad_t + plot_h).to_string() class="svg-axis" />
                <text x=(pad_l + plot_w / 2.0).to_string() y=(h - 8.0).to_string() text-anchor="middle" class="svg-axis-lbl">
                    {lang.t("← Faster Serialize Time (log) →", "← 更快的序列化耗时（对数） →")}
                </text>
                <text x="14" y=(pad_t + plot_h / 2.0).to_string() text-anchor="middle" transform=format!("rotate(-90 14 {})", pad_t + plot_h / 2.0) class="svg-axis-lbl">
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
