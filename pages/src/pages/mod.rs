pub mod datasets;
pub mod home;
pub mod methodology;
pub mod not_found;
pub mod serialization;

use crate::route::Route;
use leptos::prelude::*;

pub fn page_view(route: Route) -> impl IntoView {
    match route {
        Route::Home(lang) => view! { <home::HomePage lang=lang /> }.into_any(),
        Route::Serialization(lang) => {
            view! { <serialization::SerializationPage lang=lang /> }.into_any()
        }
        Route::Datasets(lang) => view! { <datasets::DatasetsPage lang=lang /> }.into_any(),
        Route::Methodology(lang) => view! { <methodology::MethodologyPage lang=lang /> }.into_any(),
        Route::NotFound(lang) => view! { <not_found::NotFoundPage lang=lang /> }.into_any(),
    }
}
