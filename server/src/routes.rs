use crate::state::AppState;
use axum::{Router, extract::State, http::StatusCode, routing::get};
use std::path::Path;
use tower_http::services::ServeDir;

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/api/example", get(goto_next_round))
        //pictures can be accessed in html by using /pictures/"name"
        .nest_service("/pictures", ServeDir::new("data/photos"))
        .with_state(state)
        .fallback_service(ServeDir::new(require_client_dir()))
}

fn require_client_dir() -> &'static Path {
    let path = Path::new("client/");
    if !path.is_dir() {
        panic!(
            "client directory {} does not exist, cannot display website",
            path.display()
        )
    }
    path
}

async fn goto_next_round(State(state): State<AppState>) -> StatusCode {
    state
        .roundmanager
        .lock()
        .expect("Roundmanager locked somewhere else")
        .get_next_round()
        .ok_or(StatusCode::NOT_FOUND)
        .unwrap();
    StatusCode::NO_CONTENT
}
