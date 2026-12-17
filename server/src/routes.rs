//local imports
use crate::game::GuessResults;
use crate::state::AppState;
use crate::{data::LatLng, game::gamemodes::MultipleRounds};
use campusguessr_db::sessions;

//other imports
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use axum_extra::extract::CookieJar;
use serde::Serialize;
use std::path::Path;
use tower_http::services::ServeDir;

pub fn app(state: AppState) -> Router {
    Router::new()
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
    cookie_jar: CookieJar,
    State(state): State<AppState>,
) -> Result<Json<ReturnedRound>, StatusCode> {
    let (session, _cookie_jar) = state
        .get_or_generate_cookie(cookie_jar)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let index = usize::try_from(session.file_id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rmanager = state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let round = rmanager.get_current_round(index);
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
    State(state): State<AppState>,
    cookie_jar: CookieJar,
) -> Result<(CookieJar, StatusCode), StatusCode> {
    let (session, cookie_jar) = state
        .get_or_generate_cookie(cookie_jar)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let index = usize::try_from(session.file_id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let new_index = i64::try_from(
        state
            .roundmanager
            .lock()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .increment_location_index(index),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let conn = state
        .session_db
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    sessions::set_round(&conn, &session.id, new_index)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((cookie_jar, StatusCode::NO_CONTENT))
}

async fn random_round_index(
    State(state): State<AppState>,
    cookie_jar: CookieJar,
) -> Result<(CookieJar, StatusCode), StatusCode> {
    let (session, cookie_jar) = state
        .get_or_generate_cookie(cookie_jar)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let new_index = i64::try_from(
        state
            .roundmanager
            .lock()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .randomize_location_index(),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let conn = state
        .session_db
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    sessions::set_round(&conn, &session.id, new_index)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((cookie_jar, StatusCode::NO_CONTENT))
}

async fn submit_guess(
    cookie_jar: CookieJar,
    State(state): State<AppState>,
    Json(guessed_coordinates): Json<LatLng>,
) -> Result<(CookieJar, Json<GuessResults>), StatusCode> {
    let (session, cookie_jar) = state
        .get_or_generate_cookie(cookie_jar)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let index = usize::try_from(session.file_id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rmanager = state
        .roundmanager
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let round = rmanager.get_current_round(index);

    let result = round.evaluate_guess(guessed_coordinates);

    let conn = state
        .session_db
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    sessions::mark_answered(&conn, &session.id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((cookie_jar, Json(result)))
}

async fn gamemode_start_game(
    cookie_jar: CookieJar,
    State(state): State<AppState>,
) -> Result<(CookieJar, StatusCode), StatusCode> {
    todo!();
}

async fn gamemode_get_game(
    cookie_jar: CookieJar,
    State(state): State<AppState>,
) -> Result<(CookieJar, Json<MultipleRounds>), StatusCode> {
    todo!();
}
