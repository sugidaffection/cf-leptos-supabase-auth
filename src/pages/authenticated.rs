use leptos::prelude::*;

use crate::{hooks::expect_auth, servers::Logout};

#[component]
pub fn AuthenticatedPage() -> impl IntoView {
    let auth = expect_auth();

    let logout_action = ServerAction::<Logout>::new();
    let is_disabled = logout_action.pending();

    let handle_logout = move |_| {
        logout_action.dispatch(Logout {});
        auth.clear_user();
    };

    view! {
        <div class="min-h-screen flex items-center justify-center bg-base-200">
            <div class="card w-full max-w-md shadow-xl bg-base-100">
                <div class="card-body p-6">
                    <h2 class="card-title text-2xl font-bold justify-center mb-2">{"Authenticated"}</h2>
                    <p class="text-center text-base-content/70 mb-6">{"You are authenticated"}</p>
                    <button class="btn btn-primary w-full" on:click=handle_logout disabled=is_disabled>
                        {
                            move || match is_disabled.get() {
                                true => view! {
                                    <span class="loading loading-spinner"></span>
                                    "Logging out...",
                                }.into_any(),
                                false => "Logout".into_any(),
                            }
                        }
                    </button>
                </div>
            </div>
        </div>
    }
}
