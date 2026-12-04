use std::path::Path;

pub fn format_source(source: &str) -> String {
    let mut output = String::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            output.push('\n');
            continue;
        }
        let indent = line
            .chars()
            .take_while(|character| character.is_whitespace())
            .count();
        output.push_str(&" ".repeat(indent));
        output.push_str(trimmed);
        output.push('\n');
    }
    output
}

pub fn format_file(path: impl AsRef<Path>) -> Result<bool, String> {
    let path = path.as_ref();
    let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let formatted = format_source(&source);
    if formatted == source {
        return Ok(false);
    }
    std::fs::write(path, formatted).map_err(|error| error.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_indentation_and_trims_surrounding_whitespace() {
        assert_eq!(
            format_source("  fn main() {  \n    return 0\n}"),
            "  fn main() {\n    return 0\n}\n"
        );
    }
}
