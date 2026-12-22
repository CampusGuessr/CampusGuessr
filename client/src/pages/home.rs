use leptos::prelude::*;
#[component]
pub fn Home() -> impl IntoView {
    view! {
        <div class="home">
        <header class="home-top">
            <MenuButton label="Settings"/>
            <MenuButton label="Login"/>
        </header>
        <div class="home-center">
            <img src="/assets/pinny.png" alt="Pinny" class="home-pinny"/>
            <h1 class="home-title">"CampusGuessr"</h1>
            <div class="home-menu">
                <MenuButton label="Start Game"/>
            </div>
        </div>
    </div> }
}

#[component]
fn MenuButton(#[prop(into)] label: String) -> impl IntoView {
    view! {
       <button class = "home-button">{label}</button>
    }
}
