use std::path::Path;

use axum::Router;
use tower_http::services::ServeDir;

pub fn static_site(root: &Path) -> Router {
    Router::new().fallback_service(ServeDir::new(root))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request, http::StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    const OFFER_PAGE: &str = "<h1>AI in production. Safely.</h1>";

    fn built_site() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        let offer = root.path().join("vault/ai-agents-safety-review");
        std::fs::create_dir_all(&offer).unwrap();
        std::fs::write(offer.join("index.html"), OFFER_PAGE).unwrap();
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

        let (status, body) = visit(
            static_site(root.path()),
            "/vault/ai-agents-safety-review/",
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, OFFER_PAGE);
    }
}
