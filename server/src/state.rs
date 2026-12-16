use crate::game::round_manager::{self, RoundManager};
use axum_extra::extract::cookie::{Cookie, CookieJar};
use campusguessr_db::sessions::{self, Session};
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

const COOKIE_ID: &str = "cookie_id";

#[derive(Clone)]
pub struct AppState {
    pub roundmanager: Arc<Mutex<RoundManager>>,
    pub session_db: Arc<Mutex<Connection>>,
}

impl AppState {
    pub fn new(roundmanager: round_manager::RoundManager, session_db: Connection) -> Self {
        Self {
            roundmanager: Arc::new(Mutex::new(roundmanager)),
            session_db: Arc::new(Mutex::new(session_db)),
        }
    }

    pub fn get_or_generate_cookie(
        &self,
        cookie_jar: CookieJar,
    ) -> rusqlite::Result<(Session, CookieJar)> {
        //check if cookie exists
        let conn = self.session_db.lock().unwrap();
        if let Some(cookie) = cookie_jar.get(COOKIE_ID) {
            if let Some(session) = sessions::load(&conn, cookie.value())? {
                return Ok((session, cookie_jar));
            }
        }

        //start on the first picture
        let location_index = 0;
        let cookie_id = Uuid::new_v4().to_string();

        let session = sessions::create(&conn, &cookie_id, location_index)?;

        //create new cookie
        let new_cookie = Cookie::build((COOKIE_ID, cookie_id))
            .path("/")
            .http_only(true)
            .max_age(time::Duration::days(7));

        Ok((session, cookie_jar.add(new_cookie)))
    }
}
