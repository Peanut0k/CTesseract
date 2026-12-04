//! Initial Rust-backed collection support for the bootstrap toolchain.

pub type Vector<T> = Vec<T>;
pub fn vector<T>() -> Vec<T> {
    Vec::new()
}
