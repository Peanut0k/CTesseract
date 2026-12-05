//! v0.7 filesystem API scaffold.

pub fn exists(path: &str) -> std::io::Result<bool> {
    Ok(std::path::Path::new(path).exists())
}
pub fn read_to_string(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}
