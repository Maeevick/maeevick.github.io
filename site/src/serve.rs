use std::path::Path;

use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

const NOT_FOUND_PAGE: &str = "404.html";

pub fn static_site(root: &Path) -> Router {
    let files = ServeDir::new(root)
        .append_index_html_on_directories(true)
        .not_found_service(ServeFile::new(root.join(NOT_FOUND_PAGE)));
    Router::new().fallback_service(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request, http::StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    const OFFER_PAGE: &str = "<h1>AI in production. Safely.</h1>";
    const NOT_FOUND_PAGE: &str = "<h1>Page not found</h1>";

    fn built_site() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        let offer = root.path().join("vault/ai-agents-safety-review");
        std::fs::create_dir_all(&offer).unwrap();
        std::fs::write(offer.join("index.html"), OFFER_PAGE).unwrap();
        std::fs::write(root.path().join("404.html"), NOT_FOUND_PAGE).unwrap();
        root
    }

    async fn visit(site: Router, path: &str) -> (StatusCode, String) {
        let request = Request::get(path).body(Body::empty()).unwrap();
        let response = site.oneshot(request).await.unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn a_visitor_reads_a_built_page_at_its_folder_path() {
        let root = built_site();

        let (status, body) =
            visit(static_site(root.path()), "/vault/ai-agents-safety-review/").await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, OFFER_PAGE);
    }

    #[tokio::test]
    async fn a_visitor_on_an_old_url_reads_the_not_found_page_with_a_404_status() {
        let root = built_site();

        let (status, body) = visit(static_site(root.path()), "/trix-lab/hello-trix/").await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, NOT_FOUND_PAGE);
    }

    #[tokio::test]
    async fn a_visitor_typing_a_folder_without_its_slash_is_sent_to_the_slash_form() {
        let root = built_site();
        let request = Request::get("/vault/ai-agents-safety-review")
            .body(Body::empty())
            .unwrap();

        let response = static_site(root.path()).oneshot(request).await.unwrap();

        assert!(response.status().is_redirection());
        assert_eq!(
            response.headers()["location"],
            "/vault/ai-agents-safety-review/"
        );
    }
}
