mod data;
mod game;
mod routes;
mod state;
mod middleware;

use crate::{game::round_manager, state::AppState};

#[tokio::main]
async fn main() {
    //get data from database
    let locations = data::get_locations();

    //create roundmanager
    let rmanager = round_manager::RoundManager::new(locations);

    //initialize server
    let state = AppState::new(rmanager.expect("no locations in location_vector"));

    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
