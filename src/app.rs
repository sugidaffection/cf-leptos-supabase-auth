use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet};
use leptos_router::{
    components::{Outlet, ProtectedParentRoute, ProtectedRoute, Route, Router, Routes},
    path, StaticSegment,
};

use crate::{
    hooks::{expect_auth, provide_auth},
    pages::{AuthenticatedPage, HomePage, LoginPage, RegisterPage},
    servers::get_user,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en" data-theme="light">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();
    provide_auth();

    let auth = expect_auth();
    let user_resource = OnceResource::new(get_user());
    let is_loading = RwSignal::new(true);

    Effect::new({
        let auth = auth.clone();
        move || match user_resource.get() {
            Some(Ok(user)) => {
                auth.set_user(user);
                is_loading.set(false);
            }
            Some(Err(_)) => {
                is_loading.set(false);
            }
            None => {}
        }
    });

    let is_authenticated = {
        let auth = auth.clone();
        move || {
            if is_loading.get() {
                None
            } else {
                Some(auth.is_authenticated())
            }
        }
    };
    let is_unauthenticated = move || {
        if is_loading.get() {
            None
        } else {
            Some(!auth.is_authenticated())
        }
    };

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/cf-leptos-supabase-auth.css" />

        // content for this welcome page
        <Router>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <ProtectedParentRoute
                        condition=is_unauthenticated
                        redirect_path=|| "/authenticated"
                        path=path!("/")
                        view=Outlet
                        fallback=LoadingScreen
                    >
                        <Route path=StaticSegment("") view=HomePage />
                        <Route path=StaticSegment("login") view=LoginPage />
                        <Route path=StaticSegment("register") view=RegisterPage />
                    </ProtectedParentRoute>
                    <ProtectedRoute
                        condition=is_authenticated
                        redirect_path=|| "/login"
                        path=StaticSegment("authenticated")
                        view=AuthenticatedPage
                        fallback=LoadingScreen
                    />
                </Routes>
            </main>
        </Router>
    }
}

#[component]
pub fn LoadingScreen() -> impl IntoView {
    view! {
        <div class="min-h-screen flex items-center justify-center bg-base-200">
            <div class="text-center">
                <div class="flex justify-center mb-4">
                    <div class="loading loading-spinner loading-lg"></div>
                </div>
                <h2 class="text-2xl font-bold mb-2">"Loading..."</h2>
                <p class="text-gray-600">"Please wait while we prepare your content"</p>
            </div>
        </div>
    }
}
