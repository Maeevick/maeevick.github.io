use leptos::prelude::*;
use leptos_meta::{Html, Link, Meta, Title};

use crate::i18n::Lang;
use crate::i18n::Twins;
use crate::layout::{BookingLink, SiteFooter, SiteHeader, SocialMeta};
use crate::links;
use crate::pages::offer_copy::{FaqCopy, OfferCopy, TierCopy};

const SITE: &str = "https://www.maeevick.com";
const PRIMARY_BUTTON: &str = "inline-flex min-h-12 items-center rounded-md bg-workshop px-5.5 font-bold text-bg no-underline hover:text-bg";
const SECONDARY_BUTTON: &str =
    "inline-flex min-h-12 items-center rounded-md border border-border px-5.5 no-underline";
const SECTION_TITLE: &str = "text-section font-bold";
const ANSWER: &str = "mt-2.5 text-note text-text-soft";
const TIER_COLOURS: [(&str, &str); 3] = [
    ("text-codex", "border-codex"),
    ("text-workshop", "border-workshop"),
    ("text-vault", "border-vault"),
];

#[component]
pub fn OfferPage(lang: Lang, twins: Twins) -> impl IntoView {
    let copy = OfferCopy::in_lang(lang);
    view! {
        <Html attr:lang=lang.code() />
        <Title text="maeevick.com - AI Agents Safety Review" />
        <Meta name="description" content=copy.meta_description />
        <SocialMeta
            lang
            title="AI in production. Safely. - AI Agents Safety Review"
            description=copy.meta_description
            path=copy.path
        />
        <Link rel="canonical" href=format!("{SITE}{}", copy.path) />
        <SiteHeader lang twins=Some(twins) />
        <main id="main">
            <Hero lang copy />
            <SoundsFamiliar copy />
            <FreeChecklist copy />
            <Tiers lang copy />
            <HowItWorks copy />
            <WhatItIsNot copy />
            <WhoYouWillWorkWith copy />
            <Questions copy />
            <FinalCall lang copy />
        </main>
        <SiteFooter lang />
    }
}

#[component]
fn Hero(lang: Lang, copy: &'static OfferCopy) -> impl IntoView {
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
                </div>
                <p class="max-w-lead text-text-soft">{copy.pitch}</p>
                <Terminal />
                <div class="mt-2 flex flex-wrap gap-3">
                    <BookingLink lang class=PRIMARY_BUTTON>{copy.book_call}</BookingLink>
                    <a href="#checklist" class=SECONDARY_BUTTON>{copy.get_checklist}</a>
                </div>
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
fn Terminal() -> impl IntoView {
    view! {
        <div lang="en" class="mt-1.5 self-start rounded-md border border-border bg-terminal px-4 py-3 text-small">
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
    }
}

#[component]
fn SoundsFamiliar(copy: &'static OfferCopy) -> impl IntoView {
    view! {
        <section aria-labelledby="familiar-title" class="border-y border-border bg-surface">
            <div class="mx-auto flex max-w-page flex-col gap-7 px-6 py-18">
                <h2 id="familiar-title" class=SECTION_TITLE>{copy.familiar_title}</h2>
                <div class="flex flex-wrap gap-5">
                    {copy
                        .quotes
                        .iter()
                        .map(|quote| {
                            view! {
                                <figure class="min-w-0 flex-[1_1_300px] rounded-md border border-border bg-bg p-6">
                                    <blockquote class="text-quote">{*quote}</blockquote>
                                </figure>
                            }
                        })
                        .collect_view()}
                </div>
                <p class="text-text-soft">{copy.familiar_close}</p>
            </div>
        </section>
    }
}

#[component]
fn FreeChecklist(copy: &'static OfferCopy) -> impl IntoView {
    view! {
        <section id="checklist" aria-labelledby="checklist-title" class="mx-auto flex max-w-page flex-wrap items-center gap-8 px-6 py-18">
            <div class="flex min-w-0 flex-[999_1_520px] flex-col gap-3.5">
                <p class="text-small text-muted">{copy.checklist_tier}</p>
                <h2 id="checklist-title" class=SECTION_TITLE>{copy.checklist_title}</h2>
                <p class="text-text-soft">{copy.checklist_pitch}</p>
                <p class="text-text-soft">{copy.checklist_close}</p>
            </div>
            <div class="flex flex-[1_1_280px] flex-col gap-2.5">
                <a
                    href=links::CHECKLIST
                    class="inline-flex min-h-12 items-center justify-center rounded-md border border-workshop px-5.5 no-underline"
                >
                    {copy.checklist_button}
                </a>
                <p class="text-center text-caption text-muted">{copy.checklist_version}</p>
            </div>
        </section>
    }
}

#[component]
fn Tiers(lang: Lang, copy: &'static OfferCopy) -> impl IntoView {
    view! {
        <section aria-labelledby="offer-title" class="border-t border-border">
            <div class="mx-auto flex max-w-page flex-col gap-7 px-6 py-18">
                <div class="flex flex-col gap-2">
                    <h2 id="offer-title" class=SECTION_TITLE>{copy.tiers_title}</h2>
                    <p class="text-note text-muted">{copy.tiers_subtitle}</p>
                </div>
                <div class="flex flex-wrap items-stretch gap-5">
                    {copy
                        .tiers
                        .iter()
                        .zip(TIER_COLOURS)
                        .map(|(tier, colours)| view! { <TierCard tier colours /> })
                        .collect_view()}
                </div>
                <p class="text-caption text-muted">{copy.prices_note}</p>
                <BookingLink lang class=format!("self-start {PRIMARY_BUTTON}")>{copy.book_call}</BookingLink>
            </div>
        </section>
    }
}

#[component]
fn TierCard(tier: &'static TierCopy, colours: (&'static str, &'static str)) -> impl IntoView {
    let (accent, border) = colours;
    view! {
        <article class=format!(
            "flex min-w-0 flex-[1_1_320px] flex-col gap-3.5 rounded-md border bg-bg px-6 py-7 {border}",
        )>
            <p class=format!(
                "text-caption font-bold tracking-[0.06em] uppercase {accent}",
            )>{tier.label}</p>
            <h3 class="text-card-title font-bold">{tier.name}</h3>
            <p class="text-price font-bold">{tier.price}</p>
            <ul class="flex list-disc flex-col gap-2 pl-5 text-note text-text-soft">
                {tier.includes.iter().map(|item| view! { <li>{*item}</li> }).collect_view()}
            </ul>
        </article>
    }
}

#[component]
fn HowItWorks(copy: &'static OfferCopy) -> impl IntoView {
    view! {
        <section aria-labelledby="how-title" class="border-y border-border bg-surface">
            <div class="mx-auto flex max-w-page flex-col gap-7 px-6 py-18">
                <h2 id="how-title" class=SECTION_TITLE>{copy.how_title}</h2>
                <ol class="flex flex-wrap gap-5">
                    {copy
                        .steps
                        .iter()
                        .enumerate()
                        .map(|(index, (title, detail))| {
                            view! {
                                <li class="flex min-w-0 flex-[1_1_220px] flex-col gap-2">
                                    <span class="text-step font-bold text-workshop">{index + 1}</span>
                                    <span class="text-quote font-bold">{*title}</span>
                                    <span class="text-note text-text-soft">{*detail}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
            </div>
        </section>
    }
}

#[component]
fn WhatItIsNot(copy: &'static OfferCopy) -> impl IntoView {
    view! {
        <section aria-labelledby="not-title" class="mx-auto flex max-w-page flex-col gap-6 px-6 py-18">
            <h2 id="not-title" class=SECTION_TITLE>{copy.not_title}</h2>
            <ul class="flex flex-wrap gap-5">
                {copy
                    .limits
                    .iter()
                    .map(|(title, detail)| {
                        view! {
                            <li class="flex min-w-0 flex-[1_1_300px] flex-col gap-2 rounded-md border border-border p-6">
                                <span class="text-quote font-bold">{*title}</span>
                                <span class="text-note text-text-soft">{*detail}</span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}

#[component]
fn WhoYouWillWorkWith(copy: &'static OfferCopy) -> impl IntoView {
    view! {
        <section aria-labelledby="who-title" class="border-y border-border bg-surface">
            <div class="mx-auto flex max-w-page flex-wrap items-center gap-10 px-6 py-18">
                <img
                    src="/img/aurel-estoup.webp"
                    alt=copy.portrait_alt
                    width="220"
                    height="220"
                    loading="lazy"
                    decoding="async"
                    class="size-55 shrink-0 rounded-full object-cover"
                />
                <div class="flex min-w-0 flex-[999_1_480px] flex-col gap-3.5">
                    <h2 id="who-title" class=SECTION_TITLE>{copy.who_title}</h2>
                    <p>{copy.who_name}</p>
                    <p class="text-note text-text-soft">{copy.who_career}</p>
                    <p class="text-note text-text-soft">
                        {copy.who_past_start}
                        <span class="text-muted">{copy.who_past_aside}</span>
                        {copy.who_past_end}
                    </p>
                </div>
            </div>
        </section>
    }
}

#[component]
fn Questions(copy: &'static OfferCopy) -> impl IntoView {
    view! {
        <section aria-labelledby="faq-title" class="mx-auto flex max-w-prose flex-col gap-4 px-6 py-18">
            <h2 id="faq-title" class=format!("mb-2 {SECTION_TITLE}")>{copy.faq_title}</h2>
            {copy.faq.iter().map(|faq| view! { <Question faq /> }).collect_view()}
        </section>
    }
}

#[component]
fn Question(faq: &'static FaqCopy) -> impl IntoView {
    view! {
        <details class="border-b border-border pb-3.5">
            <summary class="min-h-11 py-2.5 font-bold">{faq.question}</summary>
            <p class=ANSWER>{faq.answer}</p>
            {(!faq.items.is_empty())
                .then(|| {
                    view! {
                        <ul class="mt-2.5 list-disc pl-5 text-note text-text-soft">
                            {faq.items.iter().map(|item| view! { <li>{*item}</li> }).collect_view()}
                        </ul>
                    }
                })}
            {(!faq.after.is_empty()).then(|| view! { <p class=ANSWER>{faq.after}</p> })}
        </details>
    }
}

#[component]
fn FinalCall(lang: Lang, copy: &'static OfferCopy) -> impl IntoView {
    view! {
        <section aria-labelledby="cta-title" class="border-t border-border">
            <div class="mx-auto flex max-w-page flex-col items-start gap-4.5 px-6 py-18">
                <h2 id="cta-title" class=SECTION_TITLE>{copy.final_title}</h2>
                <p class="text-text-soft">{copy.final_pitch}</p>
                <BookingLink lang class=PRIMARY_BUTTON>{copy.book_call}</BookingLink>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::offer_copy::HOME_TWINS;

    fn rendered_offer_page_in(lang: Lang) -> String {
        rendered_offer_page_at(lang, HOME_TWINS)
    }

    fn rendered_offer_page_at(lang: Lang, twins: Twins) -> String {
        Owner::new().with(|| {
            leptos_meta::provide_meta_context();
            view! { <OfferPage lang twins /> }.to_html()
        })
    }

    const BOTH_LANGUAGES: [(Lang, &str); 2] =
        [(Lang::En, "not a pentest"), (Lang::Fr, "pas un pentest")];

    #[test]
    fn the_offer_page_has_one_main_heading_in_each_language() {
        for (lang, _) in BOTH_LANGUAGES {
            let page = rendered_offer_page_in(lang);

            assert_eq!(page.matches("<h1").count(), 1, "{lang:?}");
        }
    }

    #[test]
    fn every_booking_link_opens_the_scoping_call_in_a_new_tab_without_sending_the_referrer() {
        for (lang, _) in BOTH_LANGUAGES {
            let page = rendered_offer_page_in(lang);

            let booking_links = page
                .matches(&format!(r#"href="{}""#, links::BOOKING))
                .count();
            let new_tab_links = page
                .matches(&format!(
                    r#"href="{}" target="_blank" rel="noopener noreferrer""#,
                    links::BOOKING
                ))
                .count();
            assert_eq!(booking_links, 3, "{lang:?}");
            assert_eq!(new_tab_links, booking_links, "{lang:?}");
        }
    }

    #[test]
    fn the_offer_never_sells_an_audit_beyond_the_terminal_joke_and_names_a_pentest_only_to_rule_it_out()
     {
        for (lang, ruling_out) in BOTH_LANGUAGES {
            let page = rendered_offer_page_in(lang).to_lowercase();

            assert_eq!(
                page.matches("audit").count(),
                page.matches("maeevick audit").count(),
                "{lang:?}"
            );
            assert_eq!(
                page.matches("pentest").count(),
                page.matches(ruling_out).count(),
                "{lang:?}"
            );
        }
    }

    #[test]
    fn the_prices_carry_the_vat_exemption_mention() {
        let page = rendered_offer_page_in(Lang::En);

        assert!(page.contains("Prices excl. VAT · TVA non applicable, art. 293 B du CGI."));
    }

    #[test]
    fn the_french_offer_page_carries_the_vat_exemption_in_french() {
        let page = rendered_offer_page_in(Lang::Fr);

        assert!(page.contains("Prix HT · TVA non applicable, art. 293 B du CGI."));
    }

    #[test]
    fn each_language_version_links_to_its_twin_marked_with_its_language() {
        let english = rendered_offer_page_in(Lang::En);
        let french = rendered_offer_page_in(Lang::Fr);

        assert!(english.contains(r#"href="/fr/" hreflang="fr" lang="fr""#));
        assert!(french.contains(r#"href="/" hreflang="en" lang="en""#));
    }

    #[test]
    fn the_french_offer_keeps_its_slogan_in_english_marked_as_english() {
        let page = rendered_offer_page_in(Lang::Fr);

        let slogan_start = page.find(r#"<div lang="en""#).expect("an english part");
        let slogan = &page[slogan_start..];
        assert!(slogan.contains("AI in production. "));
        assert!(slogan.contains("Harnessing your AI agents - secure, reliable, efficient."));
    }

    #[test]
    fn the_hero_shows_the_goblin_and_calls_to_book_or_get_the_checklist_without_a_raw_url() {
        for (lang, _) in BOTH_LANGUAGES {
            let page = rendered_offer_page_in(lang);

            assert!(page.contains(r#"src="/img/goblin.webp""#), "{lang:?}");
            assert!(page.contains(r##"href="#checklist""##), "{lang:?}");
            assert!(
                !page.contains(&format!(">{}", links::BOOKING_LABEL)),
                "{lang:?}"
            );
        }
    }

    #[test]
    fn the_offer_at_its_stable_address_links_to_its_french_twin_there() {
        let page = rendered_offer_page_at(Lang::En, crate::pages::offer_copy::STABLE_TWINS);

        assert!(page.contains(r#"href="/fr/ai-in-production-safely/" hreflang="fr" lang="fr""#));
    }
}
