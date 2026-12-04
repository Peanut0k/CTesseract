use std::fs;
use std::path::Path;

pub fn generate(source: impl AsRef<Path>, output: impl AsRef<Path>) -> Result<(), String> {
    let source = fs::read_to_string(source).map_err(|error| error.to_string())?;
    let output = output.as_ref();
    fs::create_dir_all(output).map_err(|error| error.to_string())?;
    fs::write(
        output.join("index.html"),
        format!(
            "<!doctype html><meta charset=\"utf-8\"><title>C Tesseract Docs</title><pre>{}</pre>",
            html_escape(&source)
        ),
    )
    .map_err(|error| error.to_string())?;
    Ok(())
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html_content() {
        assert_eq!(html_escape("<T & V>"), "&lt;T &amp; V&gt;");
    }
}
