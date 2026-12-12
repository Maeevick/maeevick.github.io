use leptos::prelude::*;

use crate::links;

#[component]
pub fn SiteHeader() -> impl IntoView {
    view! {
        <a
            href="#main"
            class="sr-only bg-workshop px-4 py-2 font-bold text-bg focus:not-sr-only focus:absolute focus:top-2 focus:left-2"
        >
            "Skip to content"
        </a>
        <header class="border-b border-border">
            <div class="mx-auto flex max-w-page flex-wrap items-center justify-between gap-4 px-6 py-4">
                <a href=links::HOME class="flex items-center gap-3 no-underline">
                    <span
                        role="img"
                        aria-label="Goblin avatar placeholder"
                        class="inline-block size-11 rounded-full border-2 border-dashed border-muted"
                    ></span>
                    <span class="text-xl font-bold">"maeevick"</span>
                </a>
                <nav aria-label="Main navigation">
                    <ul class="flex flex-wrap gap-x-6 gap-y-1 text-note">
                        <li><a href=links::WORKSHOP class="inline-block py-2.5 no-underline">"Workshop"</a></li>
                        <li><a href=links::CODEX class="inline-block py-2.5 no-underline">"Codex"</a></li>
                        <li><a href=links::VAULT class="inline-block py-2.5 no-underline">"Vault"</a></li>
                        <li><a href=links::ABOUT class="inline-block py-2.5 no-underline">"About"</a></li>
                    </ul>
                </nav>
            </div>
        </header>
    }
}

#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="border-t border-border">
            <div class="mx-auto flex max-w-page flex-wrap justify-between gap-x-6 gap-y-2 p-6 text-caption text-muted">
                <p>"Built with Leptos, served static from GitHub Pages. No cookies, no tracking."</p>
                <p>"Code MIT · Content CC BY-NC-SA 4.0"</p>
            </div>
        </footer>
    }
}

#[component]
pub fn BookingLink(#[prop(into)] class: String, children: Children) -> impl IntoView {
    view! {
        <a href=links::BOOKING target="_blank" rel="noopener noreferrer" class=class>
            {children()}
            <NewTabIcon />
            <span class="sr-only">" (opens in a new tab)"</span>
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
