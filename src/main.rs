mod handlers;
mod models;
mod repositories;
mod routes;
mod services;
mod state;

use crate::state::AppState;
use axum::{Router, routing::get};
use routes::users::*;

#[tokio::main]
async fn main() {
    // initialize tracing
    tracing_subscriber::fmt::init();
    let state = AppState::new();
    // build our application with a route
    let app = Router::new()
        // `GET /` goes to `root`
        .route("/", get(root))
        .nest("/users", users_routes())
        .with_state(state);

    println!("C.A.L.I.B.E.R Server started");
    println!("Listening to http://0.0.0.0:3000");
    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    // .map_err(|e| {
    //     tracing::error!("mutex poisoned: {:?}", e);
    //     StatusCode::INTERNAL_SERVER_ERROR
    // })?;
}

// basic handler that responds with a static string
async fn root() -> &'static str {
    "Hello, World!"
}
