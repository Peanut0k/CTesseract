//! UTF-8 string bootstrap support.

pub type Utf8String = String;

pub fn byte_len(value: &str) -> usize {
    value.len()
}
pub fn scalar_len(value: &str) -> usize {
    value.chars().count()
}
