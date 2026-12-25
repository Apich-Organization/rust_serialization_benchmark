//! Payload catalog & data-type coverage matrix (`/datasets/` and `/zh/datasets/`).

use crate::components::ui::SectionHead;
use crate::i18n::Lang;
use crate::route::Route;
use leptos::prelude::*;

#[component]
pub fn DatasetsPage(lang: Lang) -> impl IntoView {
    struct DatasetDoc {
        id: &'static str,
        count: &'static str,
        borrowable: bool,
        en_desc: &'static str,
        zh_desc: &'static str,
        highlights_en: &'static str,
        highlights_zh: &'static str,
    }

    const ITEMS: &[DatasetDoc] = &[
        DatasetDoc {
            id: "log",
            count: "10,000",
            borrowable: true,
            en_desc: "HTTP request logs with IPv4 addresses, methods, routes, timestamps, status codes, and byte counts.",
            zh_desc: "HTTP 请求日志集合，包含 IPv4 地址、请求方法、路径、时间戳、状态码与字节数。",
            highlights_en: "Many short ASCII strings, borrowable slices, repetitive patterns.",
            highlights_zh: "大量短 ASCII 字符串、支持零拷贝借用切片、高度可压缩重复模式。",
        },
        DatasetDoc {
            id: "mesh",
            count: "125,000 triangles",
            borrowable: false,
            en_desc: "A dense 3D triangle mesh where every triangle stores three 3D vertices and a normal vector (f32).",
            zh_desc: "高密度三维三角网格，每个三角形包含三个三维顶点与一个法向量（f32）。",
            highlights_en: "Pure floating-point throughput, fixed-layout arrays, zero strings.",
            highlights_zh: "纯浮点数组吞吐压测、定长结构体布局、无字符串字段。",
        },
        DatasetDoc {
            id: "minecraft_savedata",
            count: "500 players",
            borrowable: true,
            en_desc: "Deeply structured Minecraft player save files with inventories, entities, recipes, abilities, and coordinates.",
            zh_desc: "高度结构化的 Minecraft 玩家存档，含背包物品、实体、合成表、能力标志与坐标。",
            highlights_en: "Deep nesting, enums, Option<T>, tuples, borrowable strings.",
            highlights_zh: "深层嵌套结构、枚举、稀疏 Option<T>、元组与可借用字符串。",
        },
        DatasetDoc {
            id: "mk48",
            count: "1,000 updates",
            borrowable: false,
            en_desc: "Multiplayer game state updates from mk48.io with compact numeric invariants and bit-packable fields.",
            zh_desc: "来自 mk48.io 的多人游戏状态更新包，包含紧凑数值不变量与可位打包字段。",
            highlights_en: "Exploitable numeric ranges, varints, enums, real-time game tick framing.",
            highlights_zh: "可利用的数值范围、变长整数、枚举以及实时游戏帧结构。",
        },
        DatasetDoc {
            id: "telemetry",
            count: "500 records",
            borrowable: true,
            en_desc: "Strict synthetic observability batch designed to expose edge cases skipped by legacy datasets.",
            zh_desc: "严格合成的可观测性遥测批次，专门压测传统数据集未覆盖的边界类型与极端情况。",
            highlights_en: "Multi-byte UTF-8 & JSON escapes (\", \\, \\n), raw Vec<u8> blobs, worst-case 9–10 byte i64/u64 varints, -0.0 & high-precision floats, sparse Options, nested tags & span events.",
            highlights_zh: "多字节 UTF-8 与转义字符（\"、\\、\\n）、原始 Vec<u8> 二进制块、最坏情况 9–10 字节 i64/u64 varint、-0.0 与高精度浮点、稀疏 Option 与嵌套标签/Span。",
        },
    ];

    let cards = ITEMS
        .iter()
        .map(|d| {
            view! {
                <article class="glass dataset-card">
                    <div class="suite-top">
                        <code class="ds-id">{d.id}</code>
                        <span class="badge">{d.count}</span>
                        {if d.borrowable {
                            view! { <span class="badge badge--live">{lang.t("Borrowable", "支持借用")}</span> }.into_any()
                        } else {
                            view! { <span class="badge">{lang.t("Owned only", "仅拥有所有权")}</span> }.into_any()
                        }}
                    </div>
                    <p>{lang.t(d.en_desc, d.zh_desc)}</p>
                    <p class="ds-highlights">
                        <strong>{lang.t("Stress focus: ", "压测重点：")}</strong>
                        {lang.t(d.highlights_en, d.highlights_zh)}
                    </p>
                </article>
            }
        })
        .collect_view();

    view! {
        <section class="section page-top">
            <div class="page-wrap">
                <SectionHead
                    eyebrow=lang.t("Payloads", "测试负载")
                    title=lang.t("Payload catalog & data-type coverage", "数据集目录与数据类型覆盖")
                    lead=lang.t(
                        "Five complementary datasets covering log text, dense f32 geometry, deeply nested game saves, compact game ticks, and harsh multi-byte/binary telemetry.",
                        "五组互补数据集覆盖文本日志、高密度浮点网格、深层嵌套存档、紧凑游戏帧以及严苛的多字节/二进制遥测。"
                    )
                />
                <div class="grid grid-2">{cards}</div>

                <div class="glass table-wrap" style="margin-top:2rem">
                    <h3>{lang.t("Data-Type Coverage Matrix", "数据类型覆盖矩阵")}</h3>
                    <table class="bench-table">
                        <thead>
                            <tr>
                                <th>{lang.t("Dataset", "数据集")}</th>
                                <th>{lang.t("UTF-8 & Escapes", "多字节 UTF-8 / 转义")}</th>
                                <th>{lang.t("Raw Vec<u8>", "原始二进制块")}</th>
                                <th>{lang.t("Worst-case i64/u64", "极端 64 位整数")}</th>
                                <th>{lang.t("High-prec f64", "高精度 f64")}</th>
                                <th>{lang.t("Option<T>", "稀疏 Option")}</th>
                                <th>{lang.t("Borrowable", "借用解码")}</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr><td><code>"log"</code></td><td>"ASCII"</td><td>"—"</td><td>"—"</td><td>"—"</td><td>"—"</td><td>"✓"</td></tr>
                            <tr><td><code>"mesh"</code></td><td>"—"</td><td>"—"</td><td>"—"</td><td>"f32"</td><td>"—"</td><td>"—"</td></tr>
                            <tr><td><code>"minecraft_savedata"</code></td><td>"ASCII"</td><td>"—"</td><td>"Partial"</td><td>"✓"</td><td>"✓"</td><td>"✓"</td></tr>
                            <tr><td><code>"mk48"</code></td><td>"—"</td><td>"—"</td><td>"—"</td><td>"f32"</td><td>"✓"</td><td>"—"</td></tr>
                            <tr><td><code>"telemetry"</code></td><td><strong>"✓ (CJK/Emoji/Esc)"</strong></td><td><strong>"✓"</strong></td><td><strong>"✓ (9-10B varint)"</strong></td><td><strong>"✓ (-0.0)"</strong></td><td><strong>"✓"</strong></td><td><strong>"✓"</strong></td></tr>
                        </tbody>
                    </table>
                </div>

                <div class="row" style="margin-top:2rem">
                    <a class="btn btn-primary" href=Route::Serialization(lang).path()>
                        {lang.t("View interactive results", "查看交互式评测结果")}
                    </a>
                </div>
            </div>
        </section>
    }
}
