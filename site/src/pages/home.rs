use leptos::prelude::*;
use leptos_meta::{Html, Link, Meta, Title};

use crate::i18n::Lang;
use crate::layout::{SiteFooter, SiteHeader};
use crate::links;
use crate::pages::home_copy::{HOME_TWINS, HomeCopy, TradeCopy};
use crate::pages::offer_copy::OfferCopy;

const SITE: &str = "https://www.maeevick.com";
const SECTION_TITLE: &str = "text-section font-bold";

#[component]
pub fn HomePage(lang: Lang) -> impl IntoView {
    let copy = HomeCopy::in_lang(lang);
    view! {
        <Html attr:lang=lang.code() />
        <Title text="maeevick.com" />
        <Meta name="description" content=copy.meta_description />
        <Link rel="canonical" href=format!("{SITE}{}", copy.path) />
        <SiteHeader lang twins=Some(HOME_TWINS) />
        <main id="main">
            <Hero copy />
            <Trades lang copy />
            <About copy />
            <Contact copy />
        </main>
        <SiteFooter lang />
    }
}

#[component]
fn Hero(copy: &'static HomeCopy) -> impl IntoView {
    view! {
        <section aria-labelledby="hero-title" class="mx-auto flex max-w-page flex-wrap items-center gap-12 px-6 pt-20 pb-18">
            <div class="flex min-w-0 flex-[999_1_560px] flex-col gap-4.5">
                <div lang="en" class="contents">
                <p class="text-small text-muted">"Aurel Estoup, a.k.a. Maeevick"</p>
                <h1 id="hero-title" class="text-display font-bold tracking-[-0.01em]">
                    "AI in production. " <span class="text-workshop">"Safely."</span>
                </h1>
                <p class="text-lead">"Harnessing your AI agents - secure, reliable, efficient."</p>
                <p class="text-muted">"Staff Engineer · full-stack, platform & security"</p>
                <div class="mt-1.5 self-start rounded-md border border-border bg-terminal px-4 py-3 text-small">
                    <p class="break-words whitespace-pre-wrap">
                        <span class="text-prompt">"$ "</span>
                        "maeevick audit "
                        <span class="whitespace-nowrap"><span class="text-muted">"--with"</span>" lean"</span>
                        " "
                        <span class="whitespace-nowrap"><span class="text-muted">"--with"</span>" extreme-programming"</span>
                        " "
                        <span class="whitespace-nowrap"><span class="text-muted">"--with"</span>" devsecops"</span>
                        " "
                        <span class="whitespace-nowrap text-muted">"--prod"</span>
                    </p>
                    <p class="break-words whitespace-pre-wrap">
                        <span class="text-prompt">"✔"</span>
                        " 0 goblins spotted in production"
                    </p>
                </div>
                </div>
                <a
                    href="#contact"
                    class="mt-2.5 inline-flex min-h-12 items-center self-start rounded-md bg-workshop px-5.5 font-bold text-bg no-underline hover:text-bg"
                >
                    {copy.get_in_touch}
                </a>
            </div>
            <img
                src="/img/goblin.webp"
                alt=copy.illustration_alt
                width="653"
                height="618"
                class="h-auto w-full max-w-85 flex-[1_1_260px] rounded-md border border-border"
            />
        </section>
    }
}

#[component]
fn Trades(lang: Lang, copy: &'static HomeCopy) -> impl IntoView {
    let offer = OfferCopy::in_lang(lang).path;
    let [tinkerer, scientist, operator] = &copy.trades;
    view! {
        <section aria-labelledby="bring-title" class="border-y border-border bg-surface">
            <div class="mx-auto flex max-w-page flex-col gap-8 px-6 py-18">
                <div class="flex flex-col gap-2">
                    <p class="text-small text-muted">{copy.trades_eyebrow}</p>
                    <h2 id="bring-title" class=SECTION_TITLE>{copy.trades_title}</h2>
                </div>
                <div class="flex flex-wrap gap-5">
                    <TradeCard trade=tinkerer accent="text-workshop" icon=TINKERER_ICON />
                    <TradeCard trade=scientist accent="text-codex" icon=SCIENTIST_ICON />
                    <TradeCard trade=operator accent="text-vault" icon=OPERATOR_ICON>
                        <a
                            href=offer
                            class="mt-auto py-2.5 text-note font-bold text-vault underline underline-offset-4"
                        >
                            {copy.offer_link}
                        </a>
                    </TradeCard>
                </div>
            </div>
        </section>
    }
}

const TINKERER_ICON: &[&str] = &[
    "M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z",
];
const SCIENTIST_ICON: &[&str] = &[
    "M10 2v7.5a2 2 0 0 1-.2.9L4.7 20.6a1 1 0 0 0 .9 1.4h12.8a1 1 0 0 0 .9-1.4l-5.1-10.2a2 2 0 0 1-.2-.9V2",
    "M8.5 2h7",
    "M7 16h10",
];
const OPERATOR_ICON: &[&str] = &[
    "M9 10h.01",
    "M15 10h.01",
    "M12 2a8 8 0 0 0-8 8v12l3-3 2.5 2.5L12 19l2.5 2.5L17 19l3 3V10a8 8 0 0 0-8-8z",
];

#[component]
fn TradeCard(
    trade: &'static TradeCopy,
    accent: &'static str,
    icon: &'static [&'static str],
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <article class="flex min-w-0 flex-[1_1_300px] flex-col gap-3 rounded-md border border-border bg-bg p-6">
            <p class=format!(
                "flex items-center gap-2.5 text-caption font-bold tracking-[0.06em] uppercase {accent}",
            )>
                <svg
                    aria-hidden="true"
                    width="20"
                    height="20"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    {icon.iter().map(|path| view! { <path d=*path></path> }).collect_view()}
                </svg>
                {trade.facet}
            </p>
            <h3 class="text-xl font-bold">{trade.title}</h3>
            <p class="text-note text-text-soft">{trade.pitch}</p>
            <p class="text-caption text-muted">{trade.tools}</p>
            {children.map(|children| children())}
        </article>
    }
}

#[component]
fn About(copy: &'static HomeCopy) -> impl IntoView {
    view! {
        <section id="about" aria-labelledby="about-title" class="border-b border-border">
            <div class="mx-auto flex max-w-prose flex-col gap-4 px-6 py-18">
                <h2 id="about-title" class=SECTION_TITLE>{copy.about_title}</h2>
                <p>{copy.about_intro}</p>
                <p class="text-text-soft">{copy.about_now}</p>
                <p class="text-text-soft">
                    {copy.about_past_start}
                    <span class="text-muted">{copy.about_past_aside}</span>
                    {copy.about_past_end}
                </p>
            </div>
        </section>
    }
}

#[component]
fn Contact(copy: &'static HomeCopy) -> impl IntoView {
    view! {
        <section id="contact" aria-labelledby="contact-title">
            <div class="mx-auto flex max-w-page flex-wrap items-end justify-between gap-6 px-6 pt-16 pb-10">
                <div class="flex flex-[999_1_420px] flex-col gap-2">
                    <h2 id="contact-title" class=SECTION_TITLE>{copy.get_in_touch}</h2>
                    <p class="text-note text-text-soft">{copy.contact_pitch}</p>
                </div>
                <ul class="flex flex-wrap gap-x-6 gap-y-2 text-note">
                    <li><a href=links::LINKEDIN rel="me" class="inline-block py-2.5">"LinkedIn"</a></li>
                    <li><a href=links::GITHUB rel="me" class="inline-block py-2.5">"GitHub"</a></li>
                </ul>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered_home(lang: Lang) -> String {
        Owner::new().with(|| {
            leptos_meta::provide_meta_context();
            view! { <HomePage lang /> }.to_html()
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

    #[test]
    fn the_home_has_one_main_heading_in_each_language() {
        for lang in [Lang::En, Lang::Fr] {
            let home = rendered_home(lang);

            assert_eq!(home.matches("<h1").count(), 1, "{lang:?}");
        }
    }

    #[test]
    fn the_english_home_leads_to_the_english_offer() {
        let home = rendered_home(Lang::En);

        assert!(home.contains(r#"href="/vault/ai-agents-safety-review/""#));
    }

    #[test]
    fn the_home_shows_no_email_feed_or_archived_section_until_they_are_ready() {
        for lang in [Lang::En, Lang::Fr] {
            let home = rendered_home(lang);

            for hidden in [
                "mailto:",
                "RSS",
                "Latest from the workshop",
                "Read the latest",
                "Play in your browser",
            ] {
                assert!(!home.contains(hidden), "{lang:?} shows {hidden}");
            }
        }
    }

    #[test]
    fn the_french_home_keeps_its_hero_in_english_marked_as_english() {
        let home = rendered_home(Lang::Fr);

        let hero_start = home.find(r#"<div lang="en""#).expect("an english part");
        let hero = &home[hero_start..];
        assert!(hero.contains("AI in production. "));
        assert!(hero.contains("Harnessing your AI agents - secure, reliable, efficient."));
        assert!(hero.contains("0 goblins spotted in production"));
    }
}
