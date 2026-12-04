use std::env;
use std::fs;
use std::process::ExitCode;

use ct_parser::parse;
use ct_source::SourceMap;

fn main() -> ExitCode {
    let Some(path) = env::args_os().nth(1) else {
        eprintln!("usage: ct <source.ct>");
        return ExitCode::from(2);
    };
    let path_buf = std::path::PathBuf::from(path);
    let source = match fs::read_to_string(&path_buf) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("ct: could not read {}: {error}", path_buf.display());
            return ExitCode::from(2);
        }
    };
    let mut sources = SourceMap::new();
    let file_id = sources.add(path_buf.clone(), source.clone());
    let result = parse(file_id, &source);
    for diagnostic in &result.diagnostics {
        eprintln!("{}", diagnostic.render(&sources));
    }
    if result.diagnostics.iter().any(|diagnostic| diagnostic.severity == ct_diagnostics::Severity::Error) {
        return ExitCode::FAILURE;
    }
    println!("parsed {} function(s) from {}", result.program.functions.len(), path_buf.display());
    ExitCode::SUCCESS
}
