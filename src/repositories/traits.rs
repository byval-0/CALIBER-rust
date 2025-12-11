use crate::models::user::User;

pub trait UserRepository: Send + Sync {
    fn list(&self) -> Vec<User>;
    fn create(&mut self, name: String) -> User;
}
