use ct_source::{SourceMap, Span};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
    pub span: Option<Span>,
}

impl Diagnostic {
    pub fn error(code: &'static str, message: impl Into<String>, span: Option<Span>) -> Self {
        Self {
            severity: Severity::Error,
            code,
            message: message.into(),
            span,
        }
    }
    pub fn warning(code: &'static str, message: impl Into<String>, span: Option<Span>) -> Self {
        Self {
            severity: Severity::Warning,
            code,
            message: message.into(),
            span,
        }
    }
    pub fn render(&self, sources: &SourceMap) -> String {
        let severity = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
        };
        let mut output = format!("{severity}[{}]: {}", self.code, self.message);
        if let Some(span) = self.span {
            if let Some(file) = sources.get(span.file) {
                if let Some((line, column)) = file.line_column(span.start) {
                    output.push_str(&format!("\n  --> {}:{line}:{column}", file.path.display()));
                }
            }
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ct_source::SourceMap;
    #[test]
    fn renders_a_location_when_source_is_available() {
        let mut sources = SourceMap::new();
        let id = sources.add("main.ct", "fn main() {}");
        let diagnostic = Diagnostic::error("CT0001", "example", Some(Span::new(id, 3, 7)));
        assert!(diagnostic.render(&sources).contains("main.ct:1:4"));
    }
}
