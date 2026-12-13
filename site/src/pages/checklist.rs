use leptos::prelude::*;
use leptos_meta::{Html, Link, Meta, Title};

use crate::i18n::Lang;
use crate::layout::{SiteFooter, SiteHeader, SocialMeta};
use crate::links;
use crate::pages::checklist_copy::{
    BLOCKS, Check, DATE, DATE_LABEL, FIX_FIRST, NOT_ENOUGH, PDF, PROMPT, Part, SCORES, SOURCES,
    STARTER, VERSION,
};
use crate::pages::offer_copy::OfferCopy;

const SECTION_TITLE: &str = "mt-6 text-section font-bold";
const PROSE: &str = "text-text-soft";

#[component]
pub fn ChecklistPage() -> impl IntoView {
    view! {
        <Html attr:lang="en" />
        <Title text="maeevick.com - AI Agents Safety - Founder Checklist v0.1" />
        <Meta
            name="description"
            content="24 checks · 45 minutes · no technical skills needed. Close, for free, the gaps most companies leave open with their AI assistants and agents."
        />
        <Link rel="canonical" href=format!("https://www.maeevick.com{}", links::CHECKLIST) />
        <SocialMeta
            lang=Lang::En
            title="AI Agents Safety - Founder Checklist v0.1"
            description="24 checks · 45 minutes · no technical skills needed. Close, for free, the gaps most companies leave open with their AI assistants and agents."
            path=links::CHECKLIST
        />
        <SiteHeader lang=Lang::En twins=None />
        <main id="main" class="mx-auto flex max-w-prose flex-col gap-5 px-6 pt-14 pb-18">
            <Heading />
            <HowToUse />
            <Starter />
            <TheChecklist />
            <Score />
            <Sources />
        </main>
        <SiteFooter lang=Lang::En />
    }
}

#[component]
fn Heading() -> impl IntoView {
    view! {
        <p class="text-small font-bold tracking-[0.06em] text-workshop uppercase">
            "Free · " {VERSION} " · " <time datetime=DATE>{DATE_LABEL}</time>
        </p>
        <h1 class="text-display font-bold">"AI Agents Safety - Founder Checklist " {VERSION}</h1>
        <p class="text-lead">"24 checks · 45 minutes · no technical skills needed"</p>
        <a
            href=PDF
            class="inline-flex min-h-12 items-center self-start rounded-md border border-workshop px-5.5 no-underline"
        >
            "Download the PDF (" {VERSION} ")"
        </a>
    }
}

#[component]
fn HowToUse() -> impl IntoView {
    view! {
        <h2 class=SECTION_TITLE>"How to use it"</h2>
        <p class=PROSE>
            "Answer each check with yes or no: every \"no\" is a fix, and most take minutes. Plan 45 minutes, alone or with whoever runs your tools."
        </p>
        <p class=PROSE>
            <strong class="text-text">"Who it is for:"</strong>
            " founders and leaders of startups, SMBs and mid-size companies whose teams use AI assistants or agents (ChatGPT, Claude, Le Chat, Gemini, Copilot, coding agents). A non-technical founder can run it; a CTO or security lead will go faster."
        </p>
        <p class=PROSE>
            <strong class="text-text">"The goal:"</strong>
            " close, for free, the gaps most companies leave open. The hard cases that remain are where an expert review pays off."
        </p>
        <p class=PROSE>
            <strong class="text-text">"Let your AI assistant guide you."</strong>
            " Paste this into the assistant you already use:"
        </p>
        <pre class="rounded-md border border-border bg-terminal px-4 py-3 text-small break-words whitespace-pre-wrap">
            {PROMPT}
        </pre>
        <p class=PROSE>
            "Menus change often: if a setting is not where the assistant says, check the product's help pages."
        </p>
    }
}

#[component]
fn Starter() -> impl IntoView {
    view! {
        <h2 class=SECTION_TITLE>"Not using AI agents yet? Start with these 5"</h2>
        <p class=PROSE>"Starting right costs an afternoon; cleaning up later costs weeks."</p>
        <Checks prefix="starter" checks=STARTER />
    }
}

#[component]
fn TheChecklist() -> impl IntoView {
    view! {
        <h2 class=SECTION_TITLE>"The checklist"</h2>
        <p class=PROSE>"24 checks in 6 blocks. Tick a box only when the answer is yes today."</p>
        {BLOCKS
            .iter()
            .enumerate()
            .map(|(index, block)| {
                view! {
                    <h3 class="mt-4 text-card-title font-bold text-workshop">{block.title}</h3>
                    <Checks prefix=format!("block-{}", index + 1) checks=block.checks />
                }
            })
            .collect_view()}
    }
}

#[component]
fn Checks(#[prop(into)] prefix: String, checks: &'static [Check]) -> impl IntoView {
    view! {
        <ul class="flex flex-col gap-4">
            {checks
                .iter()
                .enumerate()
                .map(|(index, check)| {
                    let id = format!("{prefix}-{}", index + 1);
                    let detail_id = format!("{id}-detail");
                    view! {
                        <li class="flex gap-3">
                            <input
                                type="checkbox"
                                id=id.clone()
                                aria-describedby=detail_id.clone()
                                class="mt-1 size-6 shrink-0 accent-workshop"
                            />
                            <div class="flex flex-col gap-1">
                                <label for=id class="font-bold">{check.title}</label>
                                <p id=detail_id class="text-note text-text-soft">{check.detail}</p>
                            </div>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

#[component]
fn Score() -> impl IntoView {
    view! {
        <h2 class=SECTION_TITLE>"Your score and what to fix first"</h2>
        <p class=PROSE>"Count your ticks out of 24, then fix the \"no\" answers in the order below."</p>
        <table class="w-full border-collapse text-left text-note">
            <thead>
                <tr class="border-b border-border">
                    <th scope="col" class="py-2 pr-3">"Score"</th>
                    <th scope="col" class="py-2 pr-3">"Where you stand"</th>
                    <th scope="col" class="py-2">"Next step"</th>
                </tr>
            </thead>
            <tbody class="text-text-soft">
                {SCORES
                    .iter()
                    .map(|(score, stand, next)| {
                        view! {
                            <tr class="border-b border-border align-top">
                                <th scope="row" class="py-2 pr-3 font-bold text-text">{*score}</th>
                                <td class="py-2 pr-3">{*stand}</td>
                                <td class="py-2">{*next}</td>
                            </tr>
                        }
                    })
                    .collect_view()}
            </tbody>
        </table>
        <p class="text-caption text-muted">
            "*Empirical order of magnitude based on field work, not a scientific statistic."
        </p>
        <p class="font-bold">"Fix first, whatever your score:"</p>
        <ol class="list-decimal pl-6 text-text-soft">
            {FIX_FIRST.iter().map(|item| view! { <li>{*item}</li> }).collect_view()}
        </ol>
        <p class="font-bold">"When the checklist is not enough:"</p>
        <ul class="list-disc pl-6 text-text-soft">
            {NOT_ENOUGH.iter().map(|item| view! { <li>{*item}</li> }).collect_view()}
        </ul>
        <p class=PROSE>
            "That is where an expert review pays off: "
            <a href=OfferCopy::in_lang(Lang::En).path class="font-bold text-workshop">
                "the AI Agents Safety Review"
            </a>
            " checks the same ground with evidence, in one week."
        </p>
    }
}

#[component]
fn Sources() -> impl IntoView {
    view! {
        <h2 class=SECTION_TITLE>"Sources and versions"</h2>
        <ul class="flex list-disc flex-col gap-2 pl-6 text-note text-text-soft">
            {SOURCES
                .iter()
                .map(|parts| {
                    view! {
                        <li>
                            {parts
                                .iter()
                                .map(|part| match part {
                                    Part::Text(text) => view! { {*text} }.into_any(),
                                    Part::Link(label, href) => {
                                        view! { <a href=*href>{*label}</a> }.into_any()
                                    }
                                })
                                .collect_view()}
                        </li>
                    }
                })
                .collect_view()}
        </ul>
        <table class="w-full border-collapse text-left text-note">
            <thead>
                <tr class="border-b border-border">
                    <th scope="col" class="py-2 pr-3">"Version"</th>
                    <th scope="col" class="py-2 pr-3">"Date"</th>
                    <th scope="col" class="py-2">"Change"</th>
                </tr>
            </thead>
            <tbody class="text-text-soft">
                <tr class="border-b border-border">
                    <th scope="row" class="py-2 pr-3 font-bold text-text">{VERSION}</th>
                    <td class="py-2 pr-3"><time datetime=DATE>{DATE}</time></td>
                    <td class="py-2">"First draft, before the first real-world reviews"</td>
                </tr>
            </tbody>
        </table>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered_checklist() -> String {
        Owner::new().with(|| {
            leptos_meta::provide_meta_context();
            view! { <ChecklistPage /> }.to_html()
        })
    }

    #[test]
    fn the_checklist_offers_5_starter_and_24_checks_each_a_labelled_checkbox() {
        let page = rendered_checklist();

        assert_eq!(page.matches(r#"type="checkbox""#).count(), 29);
        assert_eq!(page.matches("<label for=").count(), 29);
    }

    #[test]
    fn the_checklist_shows_its_version_and_date_and_links_its_pdf_and_the_offer() {
        let page = rendered_checklist();

        assert_eq!(page.matches("<h1").count(), 1);
        assert!(page.contains(r#"<time datetime="2026-12-06">6 December 2026</time>"#));
        assert!(page.contains(r#"href="/files/founder-checklist-v0.1.pdf""#));
        assert!(
            page.contains(r#"href="/ai-in-production-safely/" class="font-bold text-workshop""#)
        );
    }
}
