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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Pending,
    Polled,
    Complete,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskCapabilities {
    pub send: bool,
    pub sync: bool,
}

impl TaskCapabilities {
    pub const fn safe() -> Self {
        Self {
            send: true,
            sync: true,
        }
    }
    pub const fn send_only() -> Self {
        Self {
            send: true,
            sync: false,
        }
    }
}

#[cfg(test)]
mod task_tests {
    use super::*;

    #[test]
    fn task_capabilities_are_explicit() {
        assert!(TaskCapabilities::safe().send);
        assert!(TaskCapabilities::safe().sync);
        assert!(TaskCapabilities::send_only().send);
        assert!(!TaskCapabilities::send_only().sync);
    }
}
