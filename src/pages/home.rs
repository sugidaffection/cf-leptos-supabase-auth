use leptos::prelude::*;

use crate::components::show_data_from_api::ShowDataFromApi;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <ShowDataFromApi />
    }
}
