use leptos::prelude::*;
use leptos_meta::{Html, Link, Meta, Title};

use crate::i18n::Lang;
use crate::layout::{BookingLink, SiteFooter, SiteHeader};
use crate::links;

const PRIMARY_BUTTON: &str = "inline-flex min-h-12 items-center rounded-md bg-workshop px-5.5 font-bold text-bg no-underline hover:text-bg";
const SECONDARY_BUTTON: &str =
    "inline-flex min-h-12 items-center rounded-md border border-border px-5.5 no-underline";
const SECTION_TITLE: &str = "text-section font-bold";

#[component]
pub fn OfferPage(#[allow(unused_variables)] lang: Lang) -> impl IntoView {
    view! {
        <Html attr:lang="en" />
        <Title text="maeevick.com - AI Agents Safety Review" />
        <Meta
            name="description"
            content="An independent review of the AI agents your team already uses: what they can reach, what they can break, and how to fix it."
        />
        <Link rel="canonical" href="https://www.maeevick.com/vault/ai-agents-safety-review/" />
        <SiteHeader />
        <main id="main">
            <Hero />
            <SoundsFamiliar />
            <FreeChecklist />
            <Tiers />
            <HowItWorks />
            <WhatItIsNot />
            <WhoYouWillWorkWith />
            <Questions />
            <FinalCall />
        </main>
        <SiteFooter />
    }
}

#[component]
fn Hero() -> impl IntoView {
    view! {
        <section aria-labelledby="hero-title" class="mx-auto flex max-w-page flex-col gap-5 px-6 pt-20 pb-18">
            <p class="text-small font-bold tracking-[0.06em] text-workshop uppercase">"AI Agents Safety Review"</p>
            <h1 id="hero-title" class="text-display font-bold tracking-[-0.01em]">
                "AI in production. " <span class="text-workshop">"Safely."</span>
            </h1>
            <p class="text-lead">"Harnessing your AI agents - secure, reliable, efficient."</p>
            <p class="max-w-lead text-text-soft">
                "An independent review of the AI agents your team already uses: what they can reach, what they can break, and how to fix it. From 3,000 € excl. VAT, one week, fully remote."
            </p>
            <div class="mt-2 flex flex-wrap gap-3">
                <BookingLink class=PRIMARY_BUTTON>"Book a 30-min scoping call"</BookingLink>
                <a href="#checklist" class=SECONDARY_BUTTON>"Get the free checklist"</a>
            </div>
            <p class="text-caption break-all text-muted">
                <BookingLink class="inline-flex items-center text-muted">{links::BOOKING_LABEL}</BookingLink>
                " · plain link, no tracking"
            </p>
        </section>
    }
}

#[component]
fn SoundsFamiliar() -> impl IntoView {
    let quotes = [
        "\"My developers create more and more issues in the product, and they say it's due to AI.\"",
        "\"Some of my team members use AI for their jobs. Should I worry? I never paid for it.\"",
        "\"I have tools connected to AI agents, and I check every day that nothing went wrong.\"",
    ];
    view! {
        <section aria-labelledby="familiar-title" class="border-y border-border bg-surface">
            <div class="mx-auto flex max-w-page flex-col gap-7 px-6 py-18">
                <h2 id="familiar-title" class=SECTION_TITLE>"Sounds familiar?"</h2>
                <div class="flex flex-wrap gap-5">
                    {quotes
                        .into_iter()
                        .map(|quote| {
                            view! {
                                <figure class="min-w-0 flex-[1_1_300px] rounded-md border border-border bg-bg p-6">
                                    <blockquote class="text-quote">{quote}</blockquote>
                                </figure>
                            }
                        })
                        .collect_view()}
                </div>
                <p class="text-text-soft">
                    "You are not alone: agents went into production faster than the guardrails around them."
                </p>
            </div>
        </section>
    }
}

#[component]
fn FreeChecklist() -> impl IntoView {
    view! {
        <section id="checklist" aria-labelledby="checklist-title" class="mx-auto flex max-w-page flex-wrap items-center gap-8 px-6 py-18">
            <div class="flex min-w-0 flex-[999_1_520px] flex-col gap-3.5">
                <p class="text-small text-muted">"Tier 0 · Free"</p>
                <h2 id="checklist-title" class=SECTION_TITLE>"Start free: the founder checklist"</h2>
                <p class="text-text-soft">
                    "24 yes-or-no checks in 6 blocks, plus 5 to start safely if you are not using agents yet. About 45 minutes, with the AI assistant you already pay for as your guide. Updated as the field moves."
                </p>
                <p class="text-text-soft">"If you never need me after that: congratulations, you did well."</p>
            </div>
            <div class="flex flex-[1_1_280px] flex-col gap-2.5">
                <a
                    href=links::CHECKLIST
                    class="inline-flex min-h-12 items-center justify-center rounded-md border border-workshop px-5.5 no-underline"
                >
                    "Read the checklist"
                </a>
                <p class="text-center text-caption text-muted">"v0.1 · December 2026"</p>
            </div>
        </section>
    }
}

struct Tier {
    label: &'static str,
    name: &'static str,
    price: &'static str,
    accent: &'static str,
    border: &'static str,
    includes: &'static [&'static str],
}

static TIERS: [Tier; 3] = [
    Tier {
        label: "Tier 1 · Essential",
        name: "AI Agents Safety Review",
        price: "3,000 €",
        accent: "text-codex",
        border: "border-codex",
        includes: &[
            "1 week, fully remote",
            "Up to 5 interviews with your key roles",
            "Read-only review of agent setups, repositories and CI",
            "A security check of the web apps and APIs your agents touch",
            "A report with the key fixes, presented in a 30-min call",
            "2 hours of support over 3 months",
            "1 progress review call at 3 months",
        ],
    },
    Tier {
        label: "Tier 2 · In depth",
        name: "Advanced AI Agents Safety Assessment",
        price: "5,000 €",
        accent: "text-workshop",
        border: "border-workshop",
        includes: &[
            "2 weeks, remote (on-site possible, extra cost)",
            "Up to 10 interviews",
            "In-depth safety and security plan",
            "A deeper security check of the web apps and APIs your agents touch",
            "One business goal, assessed and planned",
            "Presented in a 1-hour delivery call",
            "4 hours of support over 6 months",
            "Progress review calls at 3 and 6 months",
        ],
    },
    Tier {
        label: "Tier 3 · Hands on",
        name: "Harness your AI Agents Team",
        price: "On quote",
        accent: "text-vault",
        border: "border-vault",
        includes: &[
            "An independent Staff Engineer on your scope and goal, for up to 3 months, part time",
            "Everything in Tier 2, then the harness set up toward an advanced business goal",
            "AI governance and compliance, with your lawyer or DPO",
            "Regular syncs, a final report and the action plan",
            "8 hours of support over 12 months",
            "4 quarterly progress review calls",
            "Champagne when the goal is reached",
        ],
    },
];

#[component]
fn Tiers() -> impl IntoView {
    view! {
        <section aria-labelledby="offer-title" class="border-t border-border">
            <div class="mx-auto flex max-w-page flex-col gap-7 px-6 py-18">
                <div class="flex flex-col gap-2">
                    <h2 id="offer-title" class=SECTION_TITLE>"Three ways to work together"</h2>
                    <p class="text-note text-muted">
                        "Fixed scope, fixed price. Every tier ends with support hours and progress reviews."
                    </p>
                </div>
                <div class="flex flex-wrap items-stretch gap-5">
                    {TIERS.iter().map(|tier| view! { <TierCard tier /> }).collect_view()}
                </div>
                <p class="text-caption text-muted">"Prices excl. VAT · TVA non applicable, art. 293 B du CGI."</p>
            </div>
        </section>
    }
}

#[component]
fn TierCard(tier: &'static Tier) -> impl IntoView {
    view! {
        <article class=format!(
            "flex min-w-0 flex-[1_1_320px] flex-col gap-3.5 rounded-md border bg-bg px-6 py-7 {}",
            tier.border,
        )>
            <p class=format!(
                "text-caption font-bold tracking-[0.06em] uppercase {}",
                tier.accent,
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
fn HowItWorks() -> impl IntoView {
    let steps = [
        (
            "1",
            "Scoping call",
            "30 minutes, free. We check that a review is the right tool, and pick the tier.",
        ),
        (
            "2",
            "Review",
            "1 to 2 weeks: interviews, a read-only look at how your agents are set up, and a security check of what they touch.",
        ),
        (
            "3",
            "Readout",
            "The report and the plan, walked through on a call, fixes in priority order.",
        ),
        (
            "4",
            "Follow-up",
            "Support hours and quarterly progress reviews, for 3 to 12 months.",
        ),
    ];
    view! {
        <section aria-labelledby="how-title" class="border-y border-border bg-surface">
            <div class="mx-auto flex max-w-page flex-col gap-7 px-6 py-18">
                <h2 id="how-title" class=SECTION_TITLE>"How it works"</h2>
                <ol class="flex flex-wrap gap-5">
                    {steps
                        .into_iter()
                        .map(|(number, title, detail)| {
                            view! {
                                <li class="flex min-w-0 flex-[1_1_220px] flex-col gap-2">
                                    <span class="text-step font-bold text-workshop">{number}</span>
                                    <span class="text-quote font-bold">{title}</span>
                                    <span class="text-note text-text-soft">{detail}</span>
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
fn WhatItIsNot() -> impl IntoView {
    let limits = [
        (
            "Not a pentest",
            "A time-boxed security check of what your agents touch, not a full intrusion test. Probes are non-destructive, outside production when possible, and run with your written authorisation.",
        ),
        (
            "Not legal advice",
            "Tiers 1 and 2 flag governance and compliance risks. The in-depth work is Tier 3, with your lawyer or DPO.",
        ),
        (
            "Not hours sold",
            "You set the scope and the goal; I set my pace. You pay for a result.",
        ),
    ];
    view! {
        <section aria-labelledby="not-title" class="mx-auto flex max-w-page flex-col gap-6 px-6 py-18">
            <h2 id="not-title" class=SECTION_TITLE>"What it is not"</h2>
            <ul class="flex flex-wrap gap-5">
                {limits
                    .into_iter()
                    .map(|(title, detail)| {
                        view! {
                            <li class="flex min-w-0 flex-[1_1_300px] flex-col gap-2 rounded-md border border-border p-6">
                                <span class="text-quote font-bold">{title}</span>
                                <span class="text-note text-text-soft">{detail}</span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}

#[component]
fn WhoYouWillWorkWith() -> impl IntoView {
    view! {
        <section aria-labelledby="who-title" class="border-y border-border bg-surface">
            <div class="mx-auto flex max-w-page flex-wrap items-center gap-10 px-6 py-18">
                <img
                    src="/img/aurel-estoup.jpg"
                    alt="Aurel Estoup in his Halloween beanie and hoodie, smiling"
                    width="220"
                    height="220"
                    loading="lazy"
                    decoding="async"
                    class="size-55 shrink-0 rounded-full object-cover"
                />
                <div class="flex min-w-0 flex-[999_1_480px] flex-col gap-3.5">
                    <h2 id="who-title" class=SECTION_TITLE>"Who you will work with"</h2>
                    <p>"Aurel Estoup, a.k.a. Maeevick. Independent Staff Engineer."</p>
                    <p class="text-note text-text-soft">
                        "15+ years across full-stack web, platform, data pipelines, security and product leadership. Extreme Programming and Lean practitioner. Bug bounty hunter on HackerOne, Intigriti and YesWeHack."
                    </p>
                    <p class="text-note text-text-soft">
                        "Former archaeologist "
                        <span class="text-muted">"(digging through layers is still the job)"</span>
                        ". Working remotely from near Nantes, in French or English. The beanie comes to every call."
                    </p>
                </div>
            </div>
        </section>
    }
}

#[component]
fn Questions() -> impl IntoView {
    view! {
        <section aria-labelledby="faq-title" class="mx-auto flex max-w-prose flex-col gap-4 px-6 py-18">
            <h2 id="faq-title" class=format!("mb-2 {SECTION_TITLE}")>"Questions"</h2>
            <Question question="Do you need access to production?">
                <p class=ANSWER>"No. Read-only access to agent setups, repositories and CI is enough. I never ask for production secrets."</p>
            </Question>
            <Question question="Is it confidential?">
                <p class=ANSWER>"Yes. We sign an NDA before the review, or before the scoping call if you prefer."</p>
            </Question>
            <Question question="Which AI tools do you cover?">
                <p class=ANSWER>"All of them: ChatGPT, Claude, Le Chat, Gemini, Copilot, coding agents, custom agents and MCP servers."</p>
            </Question>
            <Question question="French or English?">
                <p class=ANSWER>"Both, for the calls and for the report."</p>
            </Question>
            <Question question="How do payment and VAT work?">
                <p class=ANSWER>"Prices are excluding VAT, and VAT does not apply (art. 293 B du CGI)."</p>
                <ul class="mt-2.5 list-disc pl-5 text-note text-text-soft">
                    <li>"One third when you sign the quote. The mission starts once it is paid."</li>
                    <li>"The rest on delivery, payable within 30 days."</li>
                    <li>"Tier 3 missions of 4 weeks or more: the rest is split monthly."</li>
                    <li>"Extra support hours: paid upfront."</li>
                    <li>"On-site travel: invoiced monthly."</li>
                </ul>
                <p class=ANSWER>"Bank transfer by default; card or SEPA debit if you prefer."</p>
            </Question>
            <Question question="We are just starting with AI. Is this for us?">
                <p class=ANSWER>"Not yet: a review needs something to review. Start with the free checklist. On the scoping call I can point you to the right people, or propose a custom start."</p>
            </Question>
        </section>
    }
}

const ANSWER: &str = "mt-2.5 text-note text-text-soft";

#[component]
fn Question(question: &'static str, children: Children) -> impl IntoView {
    view! {
        <details class="border-b border-border pb-3.5">
            <summary class="min-h-11 py-2.5 font-bold">{question}</summary>
            {children()}
        </details>
    }
}

#[component]
fn FinalCall() -> impl IntoView {
    view! {
        <section aria-labelledby="cta-title" class="border-t border-border">
            <div class="mx-auto flex max-w-page flex-col items-start gap-4.5 px-6 py-18">
                <h2 id="cta-title" class=SECTION_TITLE>"Know where you stand in one week."</h2>
                <p class="text-text-soft">"30 minutes to check whether a review fits. No commitment."</p>
                <BookingLink class=PRIMARY_BUTTON>"Book a 30-min scoping call"</BookingLink>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered_offer_page() -> String {
        rendered_offer_page_in(Lang::En)
    }

    fn rendered_offer_page_in(lang: Lang) -> String {
        Owner::new().with(|| {
            leptos_meta::provide_meta_context();
            view! { <OfferPage lang /> }.to_html()
        })
    }

    #[test]
    fn the_offer_page_has_one_main_heading() {
        let page = rendered_offer_page();

        assert_eq!(page.matches("<h1").count(), 1);
    }

    #[test]
    fn every_booking_link_opens_the_scoping_call_in_a_new_tab_without_sending_the_referrer() {
        let page = rendered_offer_page();

        let booking_links = page
            .matches(&format!(r#"href="{}""#, links::BOOKING))
            .count();
        let new_tab_links = page
            .matches(&format!(
                r#"href="{}" target="_blank" rel="noopener noreferrer""#,
                links::BOOKING
            ))
            .count();
        assert_eq!(booking_links, 3);
        assert_eq!(new_tab_links, booking_links);
    }

    #[test]
    fn the_offer_never_sells_an_audit_and_names_a_pentest_only_to_rule_it_out() {
        let page = rendered_offer_page().to_lowercase();

        assert!(!page.contains("audit"));
        assert_eq!(
            page.matches("pentest").count(),
            page.matches("not a pentest").count()
        );
    }

    #[test]
    fn the_prices_carry_the_vat_exemption_mention() {
        let page = rendered_offer_page();

        assert!(page.contains("Prices excl. VAT · TVA non applicable, art. 293 B du CGI."));
    }

    #[test]
    fn the_french_offer_page_carries_the_vat_exemption_in_french() {
        let page = rendered_offer_page_in(Lang::Fr);

        assert!(page.contains("Prix HT · TVA non applicable, art. 293 B du CGI."));
    }
}
