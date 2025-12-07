use crate::handlers::users::*;
use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn users_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_users))
        .route("/", post(create_user))
        .route("/{id}", get(get_user))
}
