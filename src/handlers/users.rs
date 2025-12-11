use crate::{AppState, models::user::User};
use axum::{Json, extract::Extension, extract::Path, extract::State, http::StatusCode};

pub async fn list_users(State(state): State<AppState>) -> Json<Vec<User>> {
    let result = state.users_service.list_users();
    Json(result)
}

pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<User>, StatusCode> {
    match state.users_service.get_user(id) {
        Some(user) => Ok(Json(user)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> (StatusCode, Json<String>) {
    let user_name = payload.name;
    state.users_service.create_user(user_name.clone());
    (StatusCode::CREATED, Json(format!("Created {}", user_name)))
}

pub async fn get_info(
    State(state): State<AppState>,
    Extension(user_id): Extension<String>,
) -> Result<Json<User>, StatusCode> {
    match state.users_service.get_user(user_id) {
        Some(user) => Ok(Json(user)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

#[derive(serde::Deserialize)]
pub struct CreateUser {
    pub name: String,
}
