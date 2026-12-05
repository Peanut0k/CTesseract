use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;

/// Stable identity of a source file within one compilation session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileId(pub u32);

/// Half-open UTF-8 byte range in a source file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub file: FileId,
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub const fn new(file: FileId, start: u32, end: u32) -> Self {
        Self { file, start, end }
    }
    pub const fn empty(file: FileId, at: u32) -> Self {
        Self::new(file, at, at)
    }
    pub const fn len(self) -> u32 {
        self.end - self.start
    }
    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }
}

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub id: FileId,
    pub path: PathBuf,
    text: Arc<str>,
}

impl SourceFile {
    pub fn new(id: FileId, path: impl Into<PathBuf>, text: impl Into<Arc<str>>) -> Self {
        Self {
            id,
            path: path.into(),
            text: text.into(),
        }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn slice(&self, span: Span) -> Option<&str> {
        if span.file != self.id {
            return None;
        }
        self.text.get(span.start as usize..span.end as usize)
    }
    /// Returns a one-based line and column. Columns count Unicode scalar values.
    pub fn line_column(&self, byte_offset: u32) -> Option<(usize, usize)> {
        let offset = byte_offset as usize;
        if offset > self.text.len() || !self.text.is_char_boundary(offset) {
            return None;
        }
        let prefix = &self.text[..offset];
        let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let line_start = prefix.rfind('\n').map_or(0, |index| index + 1);
        let column = self.text[line_start..offset].chars().count() + 1;
        Some((line, column))
    }
}

#[derive(Debug, Default)]
pub struct SourceMap {
    files: Vec<SourceFile>,
}

impl SourceMap {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add(&mut self, path: impl Into<PathBuf>, text: impl Into<Arc<str>>) -> FileId {
        let id = FileId(self.files.len() as u32);
        self.files.push(SourceFile::new(id, path, text));
        id
    }
    pub fn get(&self, id: FileId) -> Option<&SourceFile> {
        self.files.get(id.0 as usize)
    }
    pub fn files(&self) -> &[SourceFile] {
        &self.files
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedSource {
    pub text: Arc<str>,
    pub fingerprint: u64,
}

#[derive(Debug, Default)]
pub struct SourceCache {
    entries: std::collections::HashMap<PathBuf, CachedSource>,
}

impl SourceCache {
    pub fn get(&mut self, path: impl Into<PathBuf>, text: impl Into<Arc<str>>) -> CachedSource {
        let path = path.into();
        let text = text.into();
        let fingerprint = fingerprint(text.as_ref());
        if let Some(entry) = self.entries.get(&path) {
            if entry.text.as_ref() == text.as_ref() {
                return entry.clone();
            }
        }
        let entry = CachedSource { text, fingerprint };
        self.entries.insert(path, entry.clone());
        entry
    }

    pub fn lookup(&self, path: impl AsRef<Path>) -> Option<&CachedSource> {
        self.entries.get(path.as_ref())
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let mut entries: Vec<_> = self.entries.iter().collect();
        entries.sort_by(|(left, _), (right, _)| left.cmp(right));
        let mut output = String::new();
        for (source_path, cached) in entries {
            output.push_str(&format!(
                "{}	{}
",
                cached.fingerprint,
                source_path.display()
            ));
        }
        std::fs::write(path, output).map_err(|error| error.to_string())
    }

    pub fn load(&mut self, path: impl AsRef<Path>) -> Result<usize, String> {
        let path = path.as_ref();
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(error) => return Err(error.to_string()),
        };
        let mut count = 0;
        for line in text.lines() {
            let Some((fingerprint, source_path)) = line.split_once('\t') else {
                continue;
            };
            let Ok(fingerprint) = fingerprint.parse::<u64>() else {
                continue;
            };
            self.entries.insert(
                PathBuf::from(source_path),
                CachedSource {
                    text: Arc::from(""),
                    fingerprint,
                },
            );
            count += 1;
        }
        Ok(count)
    }

    pub fn is_changed(&self, path: impl AsRef<Path>, text: &str) -> bool {
        let path = path.as_ref();
        match self.entries.get(path) {
            Some(entry) if entry.text.is_empty() => entry.fingerprint != fingerprint(text),
            Some(entry) => entry.text.as_ref() != text,
            None => true,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

fn fingerprint(text: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spans_use_utf8_byte_offsets_and_columns_use_characters() {
        let file = SourceFile::new(FileId(0), "test.ct", "aé\nx");
        assert_eq!(file.slice(Span::new(FileId(0), 1, 3)), Some("é"));
        assert_eq!(file.line_column(3), Some((1, 3)));
        assert_eq!(file.line_column(4), Some((2, 1)));
    }
    #[test]
    fn source_cache_save_loads_fingerprints() {
        let directory = std::env::temp_dir().join(format!("ct-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let path = directory.join("cache.txt");
        let mut cache = SourceCache::default();
        cache.get(directory.join("main.ct"), "fn main() {}");
        cache.save(&path).unwrap();
        let mut loaded = SourceCache::default();
        assert_eq!(loaded.load(&path).unwrap(), 1);
        assert!(loaded.lookup(directory.join("main.ct")).is_some());
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn source_cache_lookup_and_change_detection() {
        let mut cache = SourceCache::default();
        let path = PathBuf::from("main.ct");
        cache.get(path.clone(), Arc::<str>::from("fn main() {}"));
        assert!(cache.lookup(&path).is_some());
        assert!(cache.is_changed(&path, "fn main() { return 0 }"));
        assert!(!cache.is_changed(&path, "fn main() {}"));
    }

    #[test]
    fn source_cache_detects_changes() {
        let mut cache = SourceCache::default();
        let first = cache.get("main.ct", "fn main() {}");
        let unchanged = cache.get("main.ct", "fn main() {}");
        let changed = cache.get("main.ct", "fn main() { return 1 }");
        assert_eq!(first.fingerprint, unchanged.fingerprint);
        assert_ne!(first.fingerprint, changed.fingerprint);
        assert_eq!(cache.len(), 1);
    }
}
