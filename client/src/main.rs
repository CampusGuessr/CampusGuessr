mod pages;

use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

use crate::pages::Home;

fn main() {
    console_error_panic_hook::set_once();

    leptos::mount::mount_to_body(App);
}

fn App() -> impl IntoView {
    view! {
        <Router>
            <main>
                <Routes fallback=|| "Not found.">
                    <Route path=path!("/") view=Home />
                </Routes>
            </main>
        </Router>
    }
}
