//! Initial Rust-backed collection support for the bootstrap toolchain.

pub type Vector<T> = Vec<T>;
pub fn vector<T>() -> Vec<T> {
    Vec::new()
}

pub trait VectorOperations<T> {
    fn ct_push(&mut self, value: T);
    fn ct_len(&self) -> usize;
    fn ct_get(&self, index: usize) -> Option<&T>;
}

impl<T> VectorOperations<T> for Vec<T> {
    fn ct_push(&mut self, value: T) {
        self.push(value);
    }
    fn ct_len(&self) -> usize {
        self.len()
    }
    fn ct_get(&self, index: usize) -> Option<&T> {
        self.get(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_operations_are_bootstrap_foundations() {
        let mut values = vector::<i32>();
        values.ct_push(7);
        assert_eq!(values.ct_len(), 1);
        assert_eq!(values.ct_get(0), Some(&7));
        assert_eq!(values.ct_get(1), None);
    }
}
