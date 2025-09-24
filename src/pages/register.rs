use crate::hooks::expect_auth;
use crate::servers::RegisterWithEmailAndPassword;
use leptos::form::ActionForm;
use leptos::prelude::*;

#[component]
pub fn RegisterPage() -> impl IntoView {
    let auth = expect_auth();
    // For now, we'll use the login action, but in a real app you would have a register action
    let register_action = ServerAction::<RegisterWithEmailAndPassword>::new();

    Effect::new(move || match register_action.value().get() {
        Some(Ok(user)) => {
            leptos::logging::log!("Registered as: {}", user.email);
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
                    <h2 class="card-title text-2xl font-bold justify-center mb-2">{"Register"}</h2>
                    <p class="text-center text-base-content/70 mb-6">{"Create a new account"}</p>

                    <ActionForm action=register_action>
                        <fieldset class="fieldset space-y-2">
                            <legend class="fieldset-legend sr-only">{"Register"}</legend>

                            <div class="space-y-1">
                                <label class="label py-1" for="name">
                                    <span class="label-text">{"Full Name"}</span>
                                </label>
                                <input
                                    id="name"
                                    type="text"
                                    name="req[fullname]"
                                    placeholder="John Doe"
                                    class="input input-bordered w-full"
                                    required
                                    autocomplete="name"
                                />
                            </div>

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
                                    autocomplete="new-email"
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
                                    autocomplete="new-password"
                                />
                            </div>

                            <div class="space-y-1">
                                <label class="label py-1" for="confirm-password">
                                    <span class="label-text">{"Confirm Password"}</span>
                                </label>
                                <input
                                    id="confirm-password"
                                    type="password"
                                    name="req[confirm_password]"
                                    placeholder="confirm password"
                                    class="input input-bordered w-full"
                                    required
                                    autocomplete="new-password"
                                />
                            </div>

                            <div class="mt-2">
                                <button type="submit" class="btn btn-primary w-full">
                                    {move || match register_action.pending().get() {
                                        true => view! { <span class="loading loading-spinner loading-sm"></span> }.into_any(),
                                        false => "Register".into_any(),
                                    }}
                                </button>
                            </div>
                        </fieldset>
                    </ActionForm>

                    {move || {
                        register_action.value().get().map(|result| {
                            match result {
                                Ok(_) => view! {
                                    <div class="alert alert-success mt-3 p-2">
                                        <span>{"Registration successful!"}</span>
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
                        {"Already have an account? "}
                        <a href="/login" class="link link-primary">{"Login"}</a>
                    </p>
                </div>
            </div>
        </div>
    }
}
