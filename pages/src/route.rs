//! Route definitions for both English (`/`) and Simplified Chinese (`/zh/`).

use crate::i18n::Lang;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Route {
    Home(Lang),
    Serialization(Lang),
    Datasets(Lang),
    Methodology(Lang),
    NotFound(Lang),
}

impl Route {
    pub fn lang(self) -> Lang {
        match self {
            Self::Home(l)
            | Self::Serialization(l)
            | Self::Datasets(l)
            | Self::Methodology(l)
            | Self::NotFound(l) => l,
        }
    }

    pub fn with_lang(self, lang: Lang) -> Self {
        match self {
            Self::Home(_) => Self::Home(lang),
            Self::Serialization(_) => Self::Serialization(lang),
            Self::Datasets(_) => Self::Datasets(lang),
            Self::Methodology(_) => Self::Methodology(lang),
            Self::NotFound(_) => Self::NotFound(lang),
        }
    }

    pub fn path(self) -> &'static str {
        match self {
            Self::Home(Lang::En) => "/",
            Self::Home(Lang::Zh) => "/zh/",
            Self::Serialization(Lang::En) => "/serialization/",
            Self::Serialization(Lang::Zh) => "/zh/serialization/",
            Self::Datasets(Lang::En) => "/datasets/",
            Self::Datasets(Lang::Zh) => "/zh/datasets/",
            Self::Methodology(Lang::En) => "/methodology/",
            Self::Methodology(Lang::Zh) => "/zh/methodology/",
            Self::NotFound(Lang::En) => "/404.html",
            Self::NotFound(Lang::Zh) => "/zh/404.html",
        }
    }

    pub fn from_path(raw: &str) -> Self {
        let path = raw.split(['?', '#']).next().unwrap_or("/");
        let normalized = if path == "/" {
            "/".to_string()
        } else {
            format!("/{}/", path.trim_matches('/'))
        };
        match normalized.as_str() {
            "/" | "/index.html/" => Self::Home(Lang::En),
            "/zh/" | "/zh/index.html/" => Self::Home(Lang::Zh),
            "/serialization/" => Self::Serialization(Lang::En),
            "/zh/serialization/" => Self::Serialization(Lang::Zh),
            "/datasets/" => Self::Datasets(Lang::En),
            "/zh/datasets/" => Self::Datasets(Lang::Zh),
            "/methodology/" => Self::Methodology(Lang::En),
            "/zh/methodology/" => Self::Methodology(Lang::Zh),
            _ if normalized.starts_with("/zh/") => Self::NotFound(Lang::Zh),
            _ => Self::NotFound(Lang::En),
        }
    }

    pub fn nav_section(self) -> &'static str {
        match self {
            Self::Home(_) => "home",
            Self::Serialization(_) => "serialization",
            Self::Datasets(_) => "datasets",
            Self::Methodology(_) => "methodology",
            Self::NotFound(_) => "",
        }
    }
}

pub fn all_routes() -> &'static [Route] {
    &[
        Route::Home(Lang::En),
        Route::Serialization(Lang::En),
        Route::Datasets(Lang::En),
        Route::Methodology(Lang::En),
        Route::Home(Lang::Zh),
        Route::Serialization(Lang::Zh),
        Route::Datasets(Lang::Zh),
        Route::Methodology(Lang::Zh),
    ]
}
