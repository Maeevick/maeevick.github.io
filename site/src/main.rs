#![recursion_limit = "256"]

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => commands::render_on_request().await,
        ["generate"] => commands::generate().await,
        ["serve", folder, address] => commands::serve(folder, address).await,
        _ => Err("usage: site [generate | serve <folder> <address>]".into()),
    }
}

#[cfg(feature = "ssr")]
mod commands {
    use std::error::Error;
    use std::path::Path;

    use leptos::prelude::*;
    use leptos_axum::{LeptosRoutes, generate_route_list_with_ssg};
    use site::app::shell;
    use site::built_site::finalize_built_site;
    use site::serve::static_site;

    const MANIFEST: &str = "Cargo.toml";

    pub async fn render_on_request() -> Result<(), Box<dyn Error>> {
        let options = get_configuration(None)?.leptos_options;
        let (routes, _) = generate_route_list_with_ssg({
            let options = options.clone();
            move || shell(options.clone())
        });
        let address = options.site_addr;
        let app = axum::Router::new()
            .leptos_routes(&options, routes, {
                let options = options.clone();
                move || shell(options.clone())
            })
            .fallback(leptos_axum::file_and_error_handler(shell))
            .with_state(options);
        let listener = tokio::net::TcpListener::bind(&address).await?;
        axum::serve(listener, app.into_make_service()).await?;
        Ok(())
    }

    pub async fn generate() -> Result<(), Box<dyn Error>> {
        let options = get_configuration(Some(MANIFEST))?.leptos_options;
        let (_, static_routes) = generate_route_list_with_ssg({
            let options = options.clone();
            move || shell(options.clone())
        });
        static_routes.generate(&options).await;
        finalize_built_site(Path::new(&*options.site_root))?;
        Ok(())
    }

    pub async fn serve(folder: &str, address: &str) -> Result<(), Box<dyn Error>> {
        let listener = tokio::net::TcpListener::bind(address).await?;
        println!("serving {folder} on http://{address}");
        axum::serve(listener, static_site(Path::new(folder))).await?;
        Ok(())
    }
}

#[cfg(not(feature = "ssr"))]
pub fn main() {}
