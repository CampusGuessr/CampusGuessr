use crate::data::{LatLng, Location};
use crate::game::round_manager::{self, Round, RoundManager};
use crate::game::scoring::{self, GuessResults};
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

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/api/next_round", post(goto_next_round))
        .route("/api/current_round", get(get_current_round))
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
    round_id: usize,
    image_path: String,
}

async fn get_current_round(
    State(state): State<AppState>,
) -> Result<Json<ReturnedRound>, StatusCode> {
    let rmanager = state.roundmanager.lock().unwrap();
    let round_id = (rmanager
        .location_index
        .checked_sub(1)
        .ok_or(StatusCode::NOT_FOUND)?)
        % rmanager.locations.len();
    let location = &rmanager.locations[round_id];

    Ok(Json(ReturnedRound {
        round_id,
        image_path: location.file_path.to_string_lossy().into_owned(),
    }))
}

async fn goto_next_round(State(state): State<AppState>) -> Result<StatusCode, StatusCode> {
    state
        .roundmanager
        .lock()
        .expect("Roundmanager locked somewhere else")
        .get_next_round()
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(StatusCode::NO_CONTENT)
}

async fn submit_guess(
    State(state): State<AppState>,
    Json(guess_lat): Json<f64>,
    Json(guess_lng): Json<f64>,
) -> Result<Json<GuessResults>, StatusCode> {
    //currently using scoring function since roundmanager has no give round function
    let rmanager = state.roundmanager.lock().unwrap();

    let round_id = (rmanager
        .location_index
        .checked_sub(1)
        .ok_or(StatusCode::NOT_FOUND)?)
        % rmanager.locations.len();
    let location = &rmanager.locations[round_id];

    let guessed_location = LatLng {
        lat: guess_lat,
        lng: guess_lng,
    };

    let result = scoring::evaluate_guess(location.coords, guessed_location);

    Ok(Json(result))
}
