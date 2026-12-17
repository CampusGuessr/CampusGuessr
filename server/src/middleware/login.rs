use axum::{Json, extract::State, http::StatusCode};
use campusguessr_db::open_read_only;
use campusguessr_db::users::{get_user_by_id};
use campusguessr_db::users::UserRole;
use tower_sessions::Session;
use serde::Serialize;

use crate::state::{AppState};

pub const USER_ID_KEY: &str = "user_id";

pub async fn register(session: Session,
    State(state): State<AppState>, Json(payload): Json<AuthPayload>,) ->Result<Json<UserInfoResult>, (StatusCode, &'static str)>  {
        let username = payload.username.trim().to_string();

        if username.chars().count() < 3 || username.chars().count() > 20 {
            return Err((StatusCode::BAD_REQUEST, "Benutzername muss 3 bis 20 Zeichen lang sein."));
        }

        if payload.password.len() < 8 || payload.password.len() > 128 {
            return Err((StatusCode::BAD_REQUEST, "Passwort muss 8 bis 128 Zeichen lang sein."));
        }

        let _permit = state.auth_limiter.acquire().await.map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Serverfehler"))?;


    }

pub async fn login(session: Session,
    State(state): State<AppState>, Json(payload): Json<AuthPayload>,) ->Result<Json<UserInfoResult>, (StatusCode, &'static str)> {
        

    }

pub async fn logout(
    session: Session,
) ->Result<StatusCode, StatusCode> {
        session
            .remove::<i64>(USER_ID_KEY)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        session 
            .cycle_id()
            .await  
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(StatusCode::NO_CONTENT)

}

pub async fn me(
    session: Session,
    State(state): State<AppState>,
) -> Result<Json<UserInfoResult>, StatusCode> {
    let user_id: Option<i64> = session
        .get(USER_ID_KEY)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let Some(user_id) = user_id else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    let db_path = state.db_path.clone();
    let user = tokio::task::spawn_blocking(move || {
        let conn = open_read_only(&db_path).ok()?;
        let user = get_user_by_id(&conn, user_id).ok()?;
        Some(UserInfoResult {
            id: user.id,
            username: user.username,
            role: user.role.as_str(),
        })
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    Ok(Json(user))
}

#[derive(serde::Serialize)]
pub struct  UserInfoResult {
    pub id: i64,
    pub username: String,
    pub role: &'static str,
}   

#[derive(serde::Deserialize)]
pub struct AuthPayload {
    pub username: String,
    pub password: String,
}