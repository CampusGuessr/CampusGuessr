use crate::data::LatLng;
use crate::game::GuessResults;
use crate::state::AppState;
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::Serialize;
use std::path::Path;
use tower_http::services::ServeDir;

use crate::middleware::login::{login, logout, me, register}; //TODO login, logout, me, register

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/api/register", post(register))
        .route("/api/login", post(login))
        .route("/api/logout", post(logout))
        .route("/api/me", post(me))

        .route("/api/next_round", post(increment_round_index))
        .route("/api/random_round", post(random_round_index))
        .route("/api/current_round_image", get(get_current_round_image))
        .route("/api/submit_guess", post(submit_guess))
        //pictures can be accessed in html by using /pictures/"name"
        .nest_service("/pictures", ServeDir::new("data/photos"))
        .fallback_service(ServeDir::new(require_client_dir()))
        .with_state(state)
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

#[derive(Serialize)]
pub struct ReturnedRound {
    image_path: String,
}

async fn get_current_round_image(
    State(state): State<AppState>,
) -> Result<Json<ReturnedRound>, StatusCode> {
    let rmanager = state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let round = rmanager.get_current_round();
    let location = round.get_location();
    let file_name = location
        .file_path
        .file_name()
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(ReturnedRound {
        image_path: format!("/pictures/{}", file_name.to_string_lossy()),
    }))
}

async fn increment_round_index(State(state): State<AppState>) -> Result<StatusCode, StatusCode> {
    state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .increment_location_index();

    Ok(StatusCode::NO_CONTENT)
}

async fn random_round_index(State(state): State<AppState>) -> Result<StatusCode, StatusCode> {
    state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .randomize_location_index();

    Ok(StatusCode::NO_CONTENT)
}

async fn submit_guess(
    State(state): State<AppState>,
    Json(guessed_coordinates): Json<LatLng>,
) -> Result<Json<GuessResults>, StatusCode> {
    let rmanager = state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let round = rmanager.get_current_round();

    let result = round.evaluate_guess(guessed_coordinates);
    Ok(Json(result))
}
