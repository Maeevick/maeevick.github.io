use leptos::prelude::*;
use leptos_meta::{Html, Meta, Title};

use crate::i18n::Lang;
use crate::layout::{SiteFooter, SiteHeader};
use crate::links;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <Html attr:lang="en" />
        <Title text="maeevick.com - Page not found" />
        <Meta name="robots" content="noindex" />
        <SiteHeader lang=Lang::En twins=None />
        <main id="main" class="mx-auto flex max-w-page flex-col gap-5 px-6 py-20">
            <h1 class="text-section font-bold">"Page not found"</h1>
            <p class="text-text-soft">"[Placeholder] The old pages are offline until the archive rework."</p>
            <a href=links::HOME class="self-start py-2.5 font-bold text-workshop">"Back to the home page"</a>
        </main>
        <SiteFooter lang=Lang::En />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_not_found_page_leads_home_in_english_and_in_french() {
        let page = Owner::new().with(|| {
            leptos_meta::provide_meta_context();
            view! { <NotFoundPage /> }.to_html()
        });

        assert!(page.contains(r#"href="/" hreflang="en" lang="en" class="#));
        assert!(page.contains(r#"href="/fr/" hreflang="fr" lang="fr" class="#));
    }
}
