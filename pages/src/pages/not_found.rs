//! 404 page.

use crate::i18n::Lang;
use crate::route::Route;
use leptos::prelude::*;

#[component]
pub fn NotFoundPage(lang: Lang) -> impl IntoView {
    view! {
        <section class="section page-top">
            <div class="page-wrap">
                <div class="glass doc-card">
                    <p class="eyebrow">"404"</p>
                    <h1>{lang.t("Page not found", "页面未找到")}</h1>
                    <p>
                        {lang.t(
                            "The requested benchmark page does not exist. Return to the hub or open the serialization suite.",
                            "请求的基准测试页面不存在，请返回总览或打开序列化基准套件。"
                        )}
                    </p>
                    <div class="row" style="margin-top:1.25rem">
                        <a class="btn btn-primary" href=Route::Home(lang).path()>
                            {lang.t("Back to Hub", "返回总览")}
                        </a>
                        <a class="btn btn-ghost" href=Route::Serialization(lang).path()>
                            {lang.t("Serialization Suite", "序列化套件")}
                        </a>
                    </div>
                </div>
            </div>
        </section>
    }
}
