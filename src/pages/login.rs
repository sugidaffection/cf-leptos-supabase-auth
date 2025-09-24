use crate::hooks::expect_auth;
use crate::servers::LoginWithEmailAndPassword;
use leptos::form::ActionForm;
use leptos::prelude::*;

#[component]
pub fn LoginPage() -> impl IntoView {
    let auth = expect_auth();
    let login_action = ServerAction::<LoginWithEmailAndPassword>::new();

    Effect::new(move || match login_action.value().get() {
        Some(Ok(user)) => {
            leptos::logging::log!("Logged in as: {}", user.email);
            auth.set_user(user);
        }
        Some(Err(e)) => {
            leptos::logging::log!("Error: {}", e);
        }
        None => {}
    });

    view! {
        <div class="min-h-screen flex items-center justify-center bg-base-200">
            <div class="card w-full max-w-md shadow-xl bg-base-100">
                <div class="card-body p-6">
                    <h2 class="card-title text-2xl font-bold justify-center mb-2">{"Login"}</h2>
                    <p class="text-center text-base-content/70 mb-6">{"Sign in to your account"}</p>

                    <ActionForm action=login_action>
                        <fieldset class="fieldset space-y-2">
                            <legend class="fieldset-legend sr-only">{"Login"}</legend>

                            <div class="space-y-1">
                                <label class="label py-1" for="email">
                                    <span class="label-text">{"Email"}</span>
                                </label>
                                <input
                                    id="email"
                                    type="email"
                                    name="req[email]"
                                    placeholder="email@example.com"
                                    class="input input-bordered w-full"
                                    required
                                />
                            </div>

                            <div class="space-y-1">
                                <label class="label py-1" for="password">
                                    <span class="label-text">{"Password"}</span>
                                </label>
                                <input
                                    id="password"
                                    type="password"
                                    name="req[password]"
                                    placeholder="password"
                                    class="input input-bordered w-full"
                                    required
                                />
                                <a href="#" class="link link-hover text-sm mt-1 inline-block">{"Forgot password?"}</a>
                            </div>

                            <div class="mt-2">
                                <button type="submit" class="btn btn-primary w-full">
                                    {move || match login_action.pending().get() {
                                        true => view! { <span class="loading loading-spinner loading-sm"></span> }.into_any(),
                                        false => "Login".into_any(),
                                    }}
                                </button>
                            </div>
                        </fieldset>
                    </ActionForm>

                    {move || {
                        login_action.value().get().map(|result| {
                            match result {
                                Ok(_) => view! {
                                    <div class="alert alert-success mt-3 p-2">
                                        <span>{"Login successful!"}</span>
                                    </div>
                                }.into_any(),
                                Err(e) => {
                                    let error_message = match e {
                                        ServerFnError::ServerError(error_message) => error_message,
                                        _ => "Something went wrong. Please try again later!".to_string(),
                                    };

                                    view! {
                                        <div class="alert alert-error mt-3 p-2">
                                            <span>{error_message}</span>
                                        </div>
                                    }.into_any()
                                },
                            }
                        })
                    }}

                    <div class="divider divider-neutral my-3">OR</div>
                    <div>
                        <button class="btn btn-outline w-full">
                            {"Continue with Google"}
                        </button>
                    </div>

                    <p class="text-center mt-3">
                        {"Don't have an account? "}
                        <a href="/register" class="link link-primary">{"Register"}</a>
                    </p>
                </div>
            </div>
        </div>
    }
}
