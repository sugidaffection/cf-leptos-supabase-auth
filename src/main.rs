#[cfg(not(feature = "tokio"))]
pub fn main() {
    // no client-side main function
    // unless we want this to work with e.g., Trunk for pure client-side testing
    // see lib.rs for hydration function instead
}

#[cfg(feature = "tokio")]
#[tokio::main]
async fn main() {
    use std::sync::Arc;

    use axum::{Extension, Router};
    use cf_leptos_supabase_auth::{
        app::{shell, App},
        register_server_functions,
    };
    use dotenvy::dotenv;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use supabase_auth::models::AuthClient;

    dotenv().ok();

    let conf = get_configuration(None).unwrap();
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);
    register_server_functions();

    let project_url =
        std::env::var("SUPABASE_PROJECT_URL").expect("SUPABASE_PROJECT_URL must be set");
    let api_key = std::env::var("SUPABASE_API_KEY").expect("SUPABASE_API_KEY must be set");
    let jwt_secret = std::env::var("SUPABASE_JWT_SECRET").expect("SUPABASE_JWT_SECRET must be set");
    let supabase_auth_client = AuthClient::new(project_url, api_key, jwt_secret);

    // build our application with a route
    let app = Router::new()
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options)
        .layer(Extension(Arc::new(supabase_auth_client)));

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}
