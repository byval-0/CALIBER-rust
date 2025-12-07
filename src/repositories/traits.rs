pub trait UserRepository: Send + Sync {
    fn list(&self) -> Vec<String>;
    fn create(&mut self, name: String);
}
