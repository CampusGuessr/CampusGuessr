use leptos::prelude::*;
#[component]
pub fn Home() -> impl IntoView {
    view! { <div class = "home">
        <h1>"CampusGuessr"</h1>
        <div class="home-menu">
            <button>"Start Game"</button>
            <button>"Login"</button>
            <button>"Settings"</button>
        </div>
    </div> }
}
