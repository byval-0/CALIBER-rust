use crate::models::user::User;

pub trait UserRepository: Send + Sync {
    fn list(&self) -> Vec<User>;
    fn get_user(&self, id: String) -> Option<User>;
    fn create(&mut self, name: String) -> User;
}
