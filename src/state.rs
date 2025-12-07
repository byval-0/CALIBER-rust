use crate::repositories::memory::users::InMemoryUserRepository;
use crate::repositories::traits::UserRepository;
use crate::services::users::UserService;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub users_repo: Arc<Mutex<dyn UserRepository>>,
    pub users_service: Arc<UserService>,
}

impl AppState {
    pub fn new() -> Self {
        let user_repo = Arc::new(Mutex::new(InMemoryUserRepository::new()));
        let user_service = UserService::new(user_repo.clone());

        Self {
            users_repo: user_repo,
            users_service: Arc::new(user_service),
        }
    }
}
