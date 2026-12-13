use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, provide_meta_context};
use leptos_router::{
    SsrMode,
    components::{Route, Router, Routes},
    path,
    static_routes::StaticRoute,
};

use crate::i18n::Lang;
use crate::pages::checklist::ChecklistPage;
use crate::pages::not_found::NotFoundPage;
use crate::pages::offer::OfferPage;
use crate::pages::offer_copy::{HOME_TWINS, STABLE_TWINS};

pub fn shell(_options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <link rel="preload" href="/fonts/SpaceMono-Regular.woff2" r#as="font" r#type="font/woff2" crossorigin="anonymous" />
                <link rel="preload" href="/fonts/SpaceMono-Bold.woff2" r#as="font" r#type="font/woff2" crossorigin="anonymous" />
                <link rel="icon" href="/favicon.ico" />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Stylesheet href="/pkg/site.css" />
        <Router>
            <Routes fallback=NotFoundPage>
                <Route
                    path=path!("/")
                    view=|| view! { <OfferPage lang=Lang::En twins=HOME_TWINS /> }
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/fr/")
                    view=|| view! { <OfferPage lang=Lang::Fr twins=HOME_TWINS /> }
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/ai-in-production-safely/")
                    view=|| view! { <OfferPage lang=Lang::En twins=STABLE_TWINS /> }
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/fr/ai-in-production-safely/")
                    view=|| view! { <OfferPage lang=Lang::Fr twins=STABLE_TWINS /> }
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/vault/founder-checklist/")
                    view=ChecklistPage
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/404")
                    view=NotFoundPage
                    ssr=SsrMode::Static(StaticRoute::new())
                />
            </Routes>
        </Router>
    }
}
