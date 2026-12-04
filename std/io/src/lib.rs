//! Bootstrap console and file IO abstractions.

pub fn print(value: impl std::fmt::Display) {
    print!("{value}");
}
pub fn println(value: impl std::fmt::Display) {
    println!("{value}");
}
