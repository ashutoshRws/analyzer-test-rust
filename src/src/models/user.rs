pub struct User {
    pub id: u32,
    pub name: String,
}

pub fn create_user(name: &str) -> User {
    User {
        id: 1,
        name: name.to_string(),
    }
}
