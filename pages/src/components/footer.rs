//! Site footer matching Apich Organization's design system.

use leptos::prelude::*;

use crate::components::ui::Icon;
use crate::route::Route;
use crate::site::*;

#[component]
pub fn Footer() -> impl IntoView {
    let current = expect_context::<RwSignal<Route>>();
    let lang = move || current.get().lang();

    view! {
        <footer class="footer">
            <div class="page-wrap footer-grid">
                <div class="footer-brand">
                    <a class="brand brand--lockup" href=move || Route::Home(lang()).path() aria-label="Apich Benchmarks — home">
                        <img
                            class="brand-logo brand-logo--light"
                            src="/assets/img/brand/apich-logo.png"
                            alt="Apich Organization"
                            width="640"
                            height="424"
                            decoding="async"
                        />
                        <img
                            class="brand-logo brand-logo--dark"
                            src="/assets/img/brand/apich-logo-dark.png"
                            alt=""
                            width="640"
                            height="424"
                            decoding="async"
                        />
                    </a>
                    <p class="footer-blurb">
                        {move || lang().t(
                            "Reproducible performance benchmarks for the Apich & Rust ecosystem.",
                            "面向 Apich 与 Rust 生态的可复现性能基准测试平台。"
                        )}
                    </p>
                    <div class="footer-social">
                        <a class="icon-btn" href=GITHUB_REPO target="_blank" rel="noopener noreferrer" aria-label="GitHub">
                            <Icon name="github" />
                        </a>
                        <a class="icon-btn" href=DOCS_SITE target="_blank" rel="noopener noreferrer" aria-label="Docs">
                            <Icon name="book" />
                        </a>
                        <a class="icon-btn" href=ORG_URL target="_blank" rel="noopener noreferrer" aria-label="apich.org">
                            <Icon name="globe" />
                        </a>
                    </div>
                </div>

                <nav class="footer-col" aria-label="Suites">
                    <h3 class="footer-head">{move || lang().t("Suites", "基准套件")}</h3>
                    <ul>
                        <li><a class="footer-link" href=move || Route::Serialization(lang()).path()>{move || lang().t("Rust Serialization", "Rust 序列化")}</a></li>
                        <li><a class="footer-link" href=move || Route::Datasets(lang()).path()>{move || lang().t("Payload Catalog", "数据集目录")}</a></li>
                        <li><a class="footer-link" href=move || Route::Methodology(lang()).path()>{move || lang().t("Methodology", "评测方法")}</a></li>
                    </ul>
                </nav>

                <nav class="footer-col" aria-label="Apich Organization">
                    <h3 class="footer-head">{move || lang().t("Organization", "组织")}</h3>
                    <ul>
                        <li><a class="footer-link" href=ORG_URL target="_blank" rel="noopener noreferrer">"apich.org"</a></li>
                        <li><a class="footer-link" href=DOCS_SITE target="_blank" rel="noopener noreferrer">{move || lang().t("Documentation", "文档中心")}</a></li>
                        <li><a class="footer-link" href=FORUM_SITE target="_blank" rel="noopener noreferrer">{move || lang().t("Forum", "社区论坛")}</a></li>
                        <li><a class="footer-link" href=OPEN_COLLECTIVE target="_blank" rel="noopener noreferrer">"Open Collective"</a></li>
                    </ul>
                </nav>

                <nav class="footer-col" aria-label="Machine-readable">
                    <h3 class="footer-head">{move || lang().t("Data & Agents", "数据与代理")}</h3>
                    <ul>
                        <li><a class="footer-link" href="/data/benchmarks.json">"benchmarks.json"</a></li>
                        <li><a class="footer-link" href="/llms.txt">"llms.txt"</a></li>
                        <li><a class="footer-link" href="/llms-full.txt">"llms-full.txt"</a></li>
                        <li><a class="footer-link" href="/sitemap.xml">"sitemap.xml"</a></li>
                    </ul>
                </nav>
            </div>

            <div class="page-wrap footer-bottom">
                <p class="footer-legal">
                    {move || lang().t(
                        "© 2026 Apich Organization. MIT License · Upstream acknowledgments in ATTRIBUTIONS.md.",
                        "© 2026 Apich Organization。MIT 许可证 · 上游致谢见 ATTRIBUTIONS.md。"
                    )}
                </p>
                <p class="footer-meta">
                    <a href="/serialization.md">"Markdown"</a>
                    <span class="dot-sep">"·"</span>
                    <a href=format!("mailto:{EMAIL_SECURITY}")>"security@apich.org"</a>
                    <span class="dot-sep">"·"</span>
                    <span>{move || lang().t("Static site, generated with Leptos", "基于 Leptos 静态生成")}</span>
                </p>
            </div>
        </footer>
    }
}
