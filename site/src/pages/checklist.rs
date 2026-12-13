use leptos::prelude::*;

use crate::i18n::Lang;
use crate::layout::{SiteFooter, SiteHeader};

#[component]
pub fn ChecklistPage() -> impl IntoView {
    view! {
        <SiteHeader lang=Lang::En twins=None />
        <main id="main"></main>
        <SiteFooter lang=Lang::En />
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
}
