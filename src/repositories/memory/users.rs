use crate::repositories::traits::UserRepository;

pub struct InMemoryUserRepository {
    items: Vec<String>,
}

impl InMemoryUserRepository {
    pub fn new() -> Self {
        Self { items: vec![] }
    }
}

impl UserRepository for InMemoryUserRepository {
    fn list(&self) -> Vec<String> {
        self.items.clone()
    }

    fn create(&mut self, name: String) {
        self.items.push(name);
    }
}
