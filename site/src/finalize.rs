const DOCUMENT_END: &str = "</html>";
const HYDRATION_MARKERS: [&str; 2] = ["<!>", "<!--HEAD-->"];

pub fn finalize_page(generated: &str) -> String {
    let (document, _hydration_bootstrap) = split_hydration_bootstrap(generated);
    HYDRATION_MARKERS
        .iter()
        .fold(document.to_string(), |page, marker| page.replace(marker, ""))
}

fn split_hydration_bootstrap(generated: &str) -> (&str, &str) {
    match generated.rfind(DOCUMENT_END) {
        Some(start) => generated.split_at(start + DOCUMENT_END.len()),
        None => (generated, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOOTSTRAP: &str = r#"<script nonce="AWI5yOilIaYsTbUHzMGnNg">__RESOLVED_RESOURCES=[];__SERIALIZED_ERRORS=[];__PENDING_RESOURCES=[];__RESOURCE_RESOLVERS=[];</script><script nonce="AWI5yOilIaYsTbUHzMGnNg">__INCOMPLETE_CHUNKS=[];</script>"#;

    fn generated_page(head: &str, body: &str) -> String {
        format!(
            r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">{head}</head><body>{body}</body></html>{BOOTSTRAP}"#
        )
    }

    #[test]
    fn a_page_without_islands_ships_no_script() {
        let generated = generated_page(
            "<!><!--HEAD--><title>AI Agents Safety Review</title>",
            "<h1>AI in production. Safely.</h1>",
        );

        let page = finalize_page(&generated);

        assert!(!page.contains("<script"));
        assert!(page.ends_with("</body></html>"));
    }

    #[test]
    fn a_page_without_islands_keeps_no_hydration_marker() {
        let generated = generated_page(
            "<!><!--HEAD--><title>AI Agents Safety Review</title>",
            "<p>Tier 1<!> · Essential</p>",
        );

        let page = finalize_page(&generated);

        assert!(!page.contains("<!>"));
        assert!(!page.contains("<!--HEAD-->"));
        assert!(page.contains("<p>Tier 1 · Essential</p>"));
    }

    #[test]
    fn a_page_with_an_island_keeps_its_markers_and_bootstraps_inside_the_body() {
        let generated = generated_page(
            "<!--HEAD--><title>Play</title>",
            r#"<leptos-island data-component="ClickCounter_1"><button>clicked <!>0<!> times</button></leptos-island>"#,
        );

        let page = finalize_page(&generated);

        assert!(page.contains("clicked <!>0<!> times"));
        assert!(page.ends_with(&format!("{BOOTSTRAP}</body></html>")));
    }
}
