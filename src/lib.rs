#[cfg(feature = "worker")]
use worker::*;

pub mod app;
mod components;

pub mod hooks;
mod models;
mod pages;
mod servers;

#[cfg(feature = "ssr")]
pub fn register_server_functions() {
    use leptos::server_fn::axum::register_explicit;

    // Add all of your server functions here
    register_explicit::<servers::LoginWithEmailAndPassword>();
    register_explicit::<servers::RegisterWithEmailAndPassword>();
    register_explicit::<servers::Logout>();
}

#[cfg(feature = "worker")]
async fn router(env: Env) -> Result<axum::Router> {
    use std::sync::Arc;

    use crate::app::*;
    use axum::{Extension, Router};
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use supabase_auth::models::AuthClient;

    let conf = get_configuration(None).unwrap();
    let leptos_options = conf.leptos_options;
    let routes = generate_route_list(App);
    register_server_functions();

    let project_url = env.var("SUPABASE_PROJECT_URL")?.to_string();
    let api_key = env.var("SUPABASE_API_KEY")?.to_string();
    let jwt_secret = env.var("SUPABASE_JWT_SECRET")?.to_string();
    let supabase_auth_client = AuthClient::new(project_url, api_key, jwt_secret);

    // build our application with a route
    Ok(Router::new()
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .with_state(leptos_options)
        .layer(Extension(Arc::new(env)))
        .layer(Extension(Arc::new(supabase_auth_client)))) // <- Allow leptos server functions to access Worker stuff
}

#[cfg(feature = "worker")]
#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    env: Env,
    _ctx: Context,
) -> Result<axum::http::Response<axum::body::Body>> {
    use tower_service::Service;

    Ok(router(env).await?.call(req).await?)
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    leptos::mount::hydrate_body(App);
}
