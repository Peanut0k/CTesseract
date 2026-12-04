//! Fundamental CT standard-library types and traits.

pub const VERSION: &str = "0.1.0-bootstrap";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Optional<T> {
    Empty,
    Present(T),
}

impl<T> Optional<T> {
    pub fn is_present(&self) -> bool {
        matches!(self, Self::Present(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_tracks_presence() {
        assert!(Optional::Present(7_i32).is_present());
        assert!(!Optional::<i32>::Empty.is_present());
    }

    #[test]
    fn result_variants_are_distinct() {
        assert_ne!(
            Result::<i32, &str>::Ok(7),
            Result::<i32, &str>::Err("error")
        );
    }
}
