use std::fs;
use std::path::{Path, PathBuf};

pub fn discover_tests(root: impl AsRef<Path>) -> Vec<PathBuf> {
    let root = root.as_ref();
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(discover_tests(&path));
            } else if path.extension().is_some_and(|extension| extension == "ct") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_nested_ct_tests() {
        let directory =
            std::env::temp_dir().join(format!("ct-test-discovery-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(directory.join("nested")).unwrap();
        std::fs::write(directory.join("nested/example.ct"), "fn main() {}").unwrap();
        let discovered = discover_tests(&directory);
        assert_eq!(discovered.len(), 1);
        let _ = std::fs::remove_dir_all(directory);
    }
}
