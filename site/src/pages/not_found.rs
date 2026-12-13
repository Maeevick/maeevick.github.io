use leptos::prelude::*;
use leptos_meta::{Html, Meta, Title};

use crate::i18n::Lang;
use crate::layout::{SiteFooter, SiteHeader};
use crate::links;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <Html attr:lang="en" />
        <Title text="maeevick.com - 404, lost in the archives" />
        <Meta name="robots" content="noindex" />
        <SiteHeader lang=Lang::En twins=None />
        <main id="main" class="mx-auto flex max-w-prose flex-col gap-5 px-6 py-20">
            <h1 class="text-section font-bold">"404 - Lost in the archives"</h1>
            <p class="text-text-soft">
                "Grimble, our archivist goblin, filed this page somewhere very logical. Only he knows where "
                <span class="text-muted">"(he calls it a classification system)"</span>
                "."
            </p>
            <p class="text-text-soft">
                "The old Workshop, Codex and Vault pages are being rebuilt. They will come back, possibly with fewer explosions."
            </p>
            <div class="self-start rounded-md border border-border bg-terminal px-4 py-3 text-small">
                <p class="break-words whitespace-pre-wrap">
                    <span class="text-prompt">"$ "</span>
                    "maeevick find "
                    <span class="text-muted">"--this-page"</span>
                </p>
                <p class="break-words whitespace-pre-wrap">
                    <span class="text-vault">"✘"</span>
                    " 1 goblin spotted in production "
                    <span class="text-muted">"(sorry)"</span>
                </p>
            </div>
            <a
                href=links::HOME
                hreflang="en"
                lang="en"
                class="inline-flex min-h-12 items-center self-start rounded-md bg-workshop px-5.5 font-bold text-bg no-underline hover:text-bg"
            >
                "Back to the home page"
            </a>
            <p lang="fr" class="mt-4 border-t border-border pt-4 text-text-soft">
                "Page introuvable\u{a0}: Grimble l'a rangée quelque part "
                <span class="text-muted">"(il appelle ça un système de classement)"</span>
                ". "
                <a href="/fr/" hreflang="fr" lang="fr" class="font-bold text-workshop">
                    "Retour à l'accueil"
                </a>
            </p>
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
