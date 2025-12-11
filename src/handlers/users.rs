use crate::{AppState, models::user::User};
use axum::{Json, extract::Path, extract::State, http::StatusCode};

pub async fn list_users(State(state): State<AppState>) -> Json<Vec<User>> {
    let result = state.users_service.list_users();
    Json(result)
}

pub async fn get_user(Path(id): Path<u64>) -> Json<String> {
    Json(format!("User {}", id))
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> (StatusCode, Json<String>) {
    let user_name = payload.name;
    state.users_service.create_user(user_name.clone());
    (StatusCode::CREATED, Json(format!("Created {}", user_name)))
}

#[derive(serde::Deserialize)]
pub struct CreateUser {
    pub name: String,
}
