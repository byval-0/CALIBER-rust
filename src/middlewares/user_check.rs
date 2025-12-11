use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::middleware::{Next, from_fn};
use axum::{body::Body, http::Request, response::Response};

pub async fn user_check(mut req: Request<Body>, next: Next) -> Result<Response, StatusCode> {
    let user_id = match req.headers().get("x-user-id") {
        Some(v) => v.to_str().unwrap_or("").to_string(),
        None => return Err(StatusCode::UNAUTHORIZED),
    };
    req.extensions_mut().insert(user_id);

    Ok(next.run(req).await)
}
