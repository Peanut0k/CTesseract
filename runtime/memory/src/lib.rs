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
