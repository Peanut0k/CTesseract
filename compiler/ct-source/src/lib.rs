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
}
