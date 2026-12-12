use std::fs;
use std::io;
use std::path::Path;

use crate::finalize::finalize_page;

pub fn finalize_built_site(root: &Path) -> io::Result<()> {
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            finalize_built_site(&path)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "html")
        {
            let generated = fs::read_to_string(&path)?;
            fs::write(&path, finalize_page(&generated))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GENERATED_PAGE: &str = r#"<!DOCTYPE html><html lang="en"><head><!--HEAD--></head><body><h1>Safely.</h1></body></html><script nonce="n">__INCOMPLETE_CHUNKS=[];</script>"#;
    const FINALIZED_PAGE: &str =
        r#"<!DOCTYPE html><html lang="en"><head></head><body><h1>Safely.</h1></body></html>"#;
    const STYLESHEET: &str = "body{background:#18181b}</html><script>";

    #[test]
    fn finalizing_a_built_site_cleans_every_page_and_leaves_other_files_untouched() {
        let root = tempfile::tempdir().unwrap();
        let offer = root.path().join("vault/ai-agents-safety-review");
        fs::create_dir_all(&offer).unwrap();
        fs::create_dir_all(root.path().join("pkg")).unwrap();
        fs::write(root.path().join("index.html"), GENERATED_PAGE).unwrap();
        fs::write(offer.join("index.html"), GENERATED_PAGE).unwrap();
        fs::write(root.path().join("pkg/site.css"), STYLESHEET).unwrap();

        finalize_built_site(root.path()).unwrap();

        assert_eq!(
            fs::read_to_string(root.path().join("index.html")).unwrap(),
            FINALIZED_PAGE
        );
        assert_eq!(
            fs::read_to_string(offer.join("index.html")).unwrap(),
            FINALIZED_PAGE
        );
        assert_eq!(
            fs::read_to_string(root.path().join("pkg/site.css")).unwrap(),
            STYLESHEET
        );
    }
}
