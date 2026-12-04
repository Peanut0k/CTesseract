//! Bootstrap allocation and deterministic destruction support.

#[derive(Debug, Clone, Copy, Default)]
pub struct AllocationStats {
    pub allocations: u64,
    pub bytes: u64,
}

#[derive(Debug, Default)]
pub struct AllocationTracker {
    stats: AllocationStats,
}

impl AllocationTracker {
    pub fn record(&mut self, bytes: u64) {
        self.stats.allocations += 1;
        self.stats.bytes += bytes;
    }
    pub fn stats(&self) -> AllocationStats {
        self.stats
    }
}

#[derive(Debug, Clone, Default)]
pub struct SharedState {
    pub strong: u32,
    pub weak: u32,
}

impl SharedState {
    pub fn strong_acquire(&mut self) -> bool {
        if self.strong == 0 {
            return false;
        }
        self.strong = self.strong.saturating_add(1);
        true
    }

    pub fn strong_release(&mut self) -> bool {
        if self.strong == 0 {
            return false;
        }
        self.strong -= 1;
        self.strong == 0
    }

    pub fn weak_acquire(&mut self) {
        self.weak = self.weak.saturating_add(1);
    }

    pub fn weak_release(&mut self) -> bool {
        if self.weak == 0 {
            return false;
        }
        self.weak -= 1;
        self.weak == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_shared_and_weak_counts() {
        let mut state = SharedState { strong: 1, weak: 1 };
        assert!(state.strong_acquire());
        assert_eq!(state.strong, 2);
        assert!(!state.strong_release());
        assert_eq!(state.strong, 1);
        assert!(state.strong_release());
        assert_eq!(state.strong, 0);
        assert!(state.weak_release());
    }
}
