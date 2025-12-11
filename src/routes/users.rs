use crate::handlers::users::*;
use crate::middlewares::user_check::*;
use crate::state::AppState;
use axum::{
    Router, middleware,
    routing::{get, post},
};

pub fn users_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_users))
        .route("/", post(create_user))
        .route("/{id}", get(get_user))
        .route(
            "/info",
            get(get_info).route_layer(middleware::from_fn(user_check)),
        )
}
