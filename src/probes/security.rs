// PROBE-SEC-001
pub const API_KEY: &str = "sk-fake-rust-probe-key-001";

// PROBE-SEC-002
pub fn build_query(user: &str) -> String {
    format!("SELECT * FROM users WHERE name = '{}'", user)
}

// PROBE-SEC-003
pub fn list_dir(path: &str) {
    let _ = std::process::Command::new("sh").arg("-c").arg(format!("ls {}", path)).spawn();
}

// PROBE-SEC-006
pub fn weak_hash(data: &[u8]) -> Vec<u8> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    data.hash(&mut h);
    h.finish().to_le_bytes().to_vec()
}
