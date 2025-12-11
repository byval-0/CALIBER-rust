use crate::{models::user::User, repositories::traits::UserRepository};
use uuid::Uuid;

pub struct InMemoryUserRepository {
    items: Vec<User>,
}

impl InMemoryUserRepository {
    pub fn new() -> Self {
        Self { items: vec![] }
    }
}

impl UserRepository for InMemoryUserRepository {
    fn list(&self) -> Vec<User> {
        self.items.clone()
    }

    fn create(&mut self, name: String) -> User {
        let id = Uuid::new_v4();
        // self.items.push(name);
        let user = User {
            id: id.to_string(),
            name: name,
        };
        self.items.push(user.clone());
        user
    }

    fn get_user(&self, id: String) -> Option<User> {
        self.items.iter().find(|user| user.id == id).cloned()
    }
}
