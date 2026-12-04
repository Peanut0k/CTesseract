//! Minimal CT runtime core for the bootstrap native executable.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanicMode {
    Abort,
    Unwind,
}

#[derive(Debug)]
pub struct Runtime {
    pub panic_mode: PanicMode,
}

impl Runtime {
    pub fn bootstrap() -> Self {
        Self {
            panic_mode: PanicMode::Abort,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_uses_safe_defaults() {
        assert_eq!(Runtime::bootstrap().panic_mode, PanicMode::Abort);
    }
}
