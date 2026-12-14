use leptos::prelude::*;
use leptos_meta::Meta;

use crate::i18n::{Lang, Twins};
use crate::links;

struct LayoutCopy {
    skip_to_content: &'static str,
    built_with: &'static str,
    licences: &'static str,
    opens_in_a_new_tab: &'static str,
    language: &'static str,
}

static EN: LayoutCopy = LayoutCopy {
    skip_to_content: "Skip to content",
    built_with: "Built with Leptos, served static from GitHub Pages. No cookies, no tracking.",
    licences: "Code MIT · Content CC BY-NC-SA 4.0",
    opens_in_a_new_tab: " (opens in a new tab)",
    language: "Language",
};

static FR: LayoutCopy = LayoutCopy {
    skip_to_content: "Aller au contenu",
    built_with: "Construit avec Leptos, servi en statique depuis GitHub Pages. Sans cookies, sans pistage.",
    licences: "Code MIT · Contenu CC BY-NC-SA 4.0",
    opens_in_a_new_tab: " (s'ouvre dans un nouvel onglet)",
    language: "Langue",
};

fn layout_copy(lang: Lang) -> &'static LayoutCopy {
    match lang {
        Lang::En => &EN,
        Lang::Fr => &FR,
    }
}

pub const SITE_URL: &str = "https://www.maeevick.com";
const SOCIAL_IMAGE: &str = "https://www.maeevick.com/img/og-image.png";
const X_CARD_IMAGE: &str = "https://www.maeevick.com/img/twitter-card.png";
const SOCIAL_IMAGE_ALT: &str =
    "AI in production. Safely. - Aurel (Maeevick), Staff Engineer: full-stack, platform & security";

#[component]
pub fn SocialMeta(
    lang: Lang,
    title: &'static str,
    description: &'static str,
    path: &'static str,
) -> impl IntoView {
    let locale = match lang {
        Lang::En => "en_US",
        Lang::Fr => "fr_FR",
    };
    view! {
        <Meta property="og:type" content="website" />
        <Meta property="og:site_name" content="maeevick.com" />
        <Meta property="og:locale" content=locale />
        <Meta property="og:title" content=title />
        <Meta property="og:description" content=description />
        <Meta property="og:url" content=format!("{SITE_URL}{path}") />
        <Meta property="og:image" content=SOCIAL_IMAGE />
        <Meta property="og:image:width" content="1200" />
        <Meta property="og:image:height" content="630" />
        <Meta property="og:image:alt" content=SOCIAL_IMAGE_ALT />
        <Meta name="twitter:card" content="summary_large_image" />
        <Meta name="twitter:image" content=X_CARD_IMAGE />
        <Meta name="twitter:image:alt" content=SOCIAL_IMAGE_ALT />
    }
}

#[component]
pub fn SiteHeader(lang: Lang, twins: Option<Twins>) -> impl IntoView {
    view! {
        <a
            href="#main"
            class="sr-only bg-workshop px-4 py-2 font-bold text-bg focus:not-sr-only focus:absolute focus:top-2 focus:left-2"
        >
            {layout_copy(lang).skip_to_content}
        </a>
        <header class="border-b border-border">
            <div class="mx-auto flex max-w-page flex-wrap items-center justify-between gap-4 px-6 py-4">
                <a href=links::HOME class="flex items-center gap-3 no-underline">
                    <img
                        src="/img/goblin-avatar.webp"
                        alt=""
                        width="44"
                        height="44"
                        class="size-11 rounded-full bg-text"
                    />
                    <span class="text-xl font-bold">"maeevick"</span>
                </a>
                {twins.map(|twins| view! { <LanguageSwitch lang twins /> })}
            </div>
        </header>
    }
}

#[component]
fn LanguageSwitch(lang: Lang, twins: Twins) -> impl IntoView {
    let link = move |target: Lang, href: &'static str, label: &'static str| {
        let current = target == lang;
        view! {
            <a
                href=href
                hreflang=target.code()
                lang=target.code()
                aria-current=current.then_some("page")
                class=if current {
                    "inline-flex min-h-11 items-center px-2 font-bold text-workshop no-underline"
                } else {
                    "inline-flex min-h-11 items-center px-2 text-muted no-underline"
                }
            >
                {label}
            </a>
        }
    };
    view! {
        <nav aria-label=layout_copy(lang).language class="flex items-center text-small">
            {link(Lang::En, twins.en, "EN")}
            <span aria-hidden="true" class="text-muted">"/"</span>
            {link(Lang::Fr, twins.fr, "FR")}
        </nav>
    }
}

#[component]
pub fn SiteFooter(lang: Lang) -> impl IntoView {
    let copy = layout_copy(lang);
    view! {
        <footer class="border-t border-border">
            <div class="mx-auto flex max-w-page flex-wrap items-center justify-between gap-x-6 gap-y-2 p-6 text-caption text-muted">
                <ul class="flex flex-wrap gap-x-6 text-note">
                    <li>
                        <ExternalLink href=links::LINKEDIN lang class="inline-flex min-h-11 items-center">
                            "LinkedIn"
                        </ExternalLink>
                    </li>
                    <li>
                        <ExternalLink href=links::GITHUB lang class="inline-flex min-h-11 items-center">
                            "GitHub"
                        </ExternalLink>
                    </li>
                </ul>
                <div class="flex flex-col gap-1 sm:items-end">
                    <p>{copy.built_with}</p>
                    <p>{copy.licences}</p>
                </div>
            </div>
        </footer>
    }
}

#[component]
pub fn BookingLink(lang: Lang, #[prop(into)] class: String, children: Children) -> impl IntoView {
    view! {
        <ExternalLink href=links::BOOKING lang class>
            {children()}
        </ExternalLink>
    }
}

#[component]
pub fn ExternalLink(
    href: &'static str,
    lang: Lang,
    #[prop(into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <a href=href target="_blank" rel="noopener noreferrer" class=class>
            {children()}
            <NewTabIcon />
            <span class="sr-only">{layout_copy(lang).opens_in_a_new_tab}</span>
        </a>
    }
}

#[component]
fn NewTabIcon() -> impl IntoView {
    view! {
        <svg
            aria-hidden="true"
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class="ml-2 shrink-0"
        >
            <path d="M15 3h6v6"></path>
            <path d="M10 14 21 3"></path>
            <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"></path>
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered_header() -> String {
        Owner::new().with(|| view! { <SiteHeader lang=Lang::En twins=None /> }.to_html())
    }

    #[test]
    fn the_header_offers_no_section_link_while_the_sections_are_empty() {
        let header = rendered_header();

        for section in ["/workshop/", "/codex/", "/vault/\"", "/#about"] {
            assert!(!header.contains(&format!("href=\"{section}")), "{section}");
        }
    }

    #[test]
    fn the_header_shows_the_goblin_avatar_as_decoration_beside_the_site_name() {
        let header = rendered_header();

        assert!(header.contains(r#"src="/img/goblin-avatar.webp" alt="""#));
    }

    #[test]
    fn the_footer_links_linkedin_and_github_in_a_new_tab_without_sending_the_referrer() {
        let footer = Owner::new().with(|| view! { <SiteFooter lang=Lang::En /> }.to_html());

        for profile in [links::LINKEDIN, links::GITHUB] {
            assert!(
                footer.contains(&format!(
                    r#"href="{profile}" target="_blank" rel="noopener noreferrer""#
                )),
                "{profile}"
            );
        }
    }
}
