use crate::{models::user::User, repositories::traits::UserRepository};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct UserService {
    user_repo: Arc<Mutex<dyn UserRepository>>,
}

impl UserService {
    pub fn new(user_repo: Arc<Mutex<dyn UserRepository>>) -> Self {
        Self { user_repo }
    }

    pub fn list_users(&self) -> Vec<User> {
        self.user_repo.lock().unwrap().list()
    }

    pub fn create_user(&self, name: String) {
        self.user_repo.lock().unwrap().create(name);
    }

    pub fn get_user(&self, id: String) -> Option<User> {
        self.user_repo.lock().unwrap().get_user(id)
    }
}
