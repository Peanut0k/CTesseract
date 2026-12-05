//! Explicit bootstrap filesystem capabilities.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Denied,
    ReadOnly,
    ReadWrite,
}

#[derive(Debug, Clone, Copy)]
pub struct FilesystemCapability {
    pub level: Capability,
}

impl FilesystemCapability {
    pub const fn denied() -> Self {
        Self {
            level: Capability::Denied,
        }
    }
    pub const fn read_only() -> Self {
        Self {
            level: Capability::ReadOnly,
        }
    }
    pub const fn read_write() -> Self {
        Self {
            level: Capability::ReadWrite,
        }
    }
}
