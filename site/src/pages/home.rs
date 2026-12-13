use leptos::prelude::*;
use leptos_meta::{Html, Meta, Title};

use crate::i18n::{Lang, Twins};
use crate::layout::{SiteFooter, SiteHeader};
use crate::pages::offer_copy::OfferCopy;

#[component]
pub fn HomePlaceholder(lang: Lang) -> impl IntoView {
    let (code, note) = match lang {
        Lang::En => (
            "en",
            "[Placeholder] The home page comes in step 5 of the rework.",
        ),
        Lang::Fr => ("fr", "[Brouillon] Version française à venir."),
    };
    view! {
        <Html attr:lang=code />
        <Title text="maeevick.com" />
        <Meta name="description" content="Harnessing your AI agents - secure, reliable, efficient." />
        <SiteHeader lang twins=Some(Twins { en: "/", fr: "/fr/" }) />
        <main id="main" class="mx-auto flex max-w-page flex-col gap-5 px-6 py-20">
            <h1 class="text-display font-bold">
                "AI in production. " <span class="text-workshop">"Safely."</span>
            </h1>
            <p class="text-muted">{note}</p>
            <a href=OfferCopy::in_lang(lang).path class="self-start py-2.5 font-bold text-workshop">"AI Agents Safety Review →"</a>
        </main>
        <SiteFooter lang />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered_home(lang: Lang) -> String {
        Owner::new().with(|| {
            leptos_meta::provide_meta_context();
            view! { <HomePlaceholder lang /> }.to_html()
        })
    }

    #[test]
    fn the_french_home_leads_to_the_french_offer() {
        let home = rendered_home(Lang::Fr);

        assert!(home.contains(r#"href="/fr/vault/ai-agents-safety-review/""#));
    }

    #[test]
    fn the_home_presents_the_three_trades_in_each_language() {
        let english = rendered_home(Lang::En);
        let french = rendered_home(Lang::Fr);

        assert!(english.contains("What I bring to your team"));
        assert!(french.contains("Ce que j'apporte à votre équipe"));
    }
}
