use crate::LOCATION_INDEX_KEY;
use crate::game::GuessResults;
use crate::state::AppState;
use crate::{LocationIndex, data::LatLng};
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::Serialize;
use std::path::Path;
use tower_http::services::ServeDir;
use tower_sessions::MemoryStore;
use tower_sessions::{Session, SessionManagerLayer};

pub fn app(state: AppState, session_layer: SessionManagerLayer<MemoryStore>) -> Router {
    Router::new()
        .route("/api/next_round", post(increment_round_index))
        .route("/api/random_round", post(random_round_index))
        .route("/api/current_round_image", get(get_current_round_image))
        .route("/api/submit_guess", post(submit_guess))
        //pictures can be accessed in html by using /pictures/"name"
        .nest_service("/pictures", ServeDir::new("data/photos"))
        .fallback_service(ServeDir::new(require_client_dir()))
        .layer(session_layer)
        .with_state(state)
}

fn require_client_dir() -> &'static Path {
    let path = Path::new("client/dist");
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
    session: Session,
    State(state): State<AppState>,
) -> Result<Json<ReturnedRound>, StatusCode> {
    let index: LocationIndex = session
        .get(LOCATION_INDEX_KEY)
        .await
        .unwrap()
        .unwrap_or_default();
    let rmanager = state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let round = rmanager.get_current_round(index.0);
    let location = round.get_location();
    let file_name = location
        .file_path
        .file_name()
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(ReturnedRound {
        image_path: format!("/pictures/{}", file_name.to_string_lossy()),
    }))
}

async fn increment_round_index(
    session: Session,
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    let index: LocationIndex = session
        .get(LOCATION_INDEX_KEY)
        .await
        .unwrap()
        .unwrap_or_default();
    let new_index = state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .increment_location_index(index.0);
    session.insert(LOCATION_INDEX_KEY, new_index).await.unwrap();

    Ok(StatusCode::NO_CONTENT)
}

async fn random_round_index(
    session: Session,
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    let new_index = state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .randomize_location_index();
    session.insert(LOCATION_INDEX_KEY, new_index).await.unwrap();

    Ok(StatusCode::NO_CONTENT)
}

async fn submit_guess(
    session: Session,
    State(state): State<AppState>,
    Json(guessed_coordinates): Json<LatLng>,
) -> Result<Json<GuessResults>, StatusCode> {
    let index: LocationIndex = session
        .get(LOCATION_INDEX_KEY)
        .await
        .unwrap()
        .unwrap_or_default();
    let rmanager = state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let round = rmanager.get_current_round(index.0);

    let result = round.evaluate_guess(guessed_coordinates);
    Ok(Json(result))
}
