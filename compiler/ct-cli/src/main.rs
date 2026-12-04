use std::env;
use std::fs;
use std::process::ExitCode;

use ct_codegen::compile_native;
use ct_parser::parse;
use ct_semantics::check;
use ct_source::SourceMap;
use ct_tir::verify;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let first = args.next();
    let (mode, path) = match first {
        Some(option) if option == "check" => ("check", args.next()),
        Some(option) if option == "build" => ("build", args.next()),
        Some(option) if option == "run" => ("run", args.next()),
        Some(path) => ("parse", Some(path)),
        None => ("parse", None),
    };

    let Some(path) = path else {
        eprintln!("usage: ct [check|build|run] <source.ct>");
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
    let parsed = parse(file_id, &source);

    let mut has_errors = false;
    for diagnostic in &parsed.diagnostics {
        eprintln!("{}", diagnostic.render(&sources));
        if diagnostic.severity == ct_diagnostics::Severity::Error {
            has_errors = true;
        }
    }
    if has_errors {
        return ExitCode::FAILURE;
    }

    match mode {
        "check" => {
            let checked = check(&parsed.program);
            for diagnostic in &checked.diagnostics {
                eprintln!("{}", diagnostic.render(&sources));
                if diagnostic.severity == ct_diagnostics::Severity::Error {
                    has_errors = true;
                }
            }
            if has_errors {
                return ExitCode::FAILURE;
            }
            if !verify(&checked.tir) {
                eprintln!("error[CT3999]: TIR-H verification failed");
                return ExitCode::FAILURE;
            }
            println!(
                "checked {} function(s) in {}",
                checked.tir.functions.len(),
                path_buf.display()
            );
        }
        "build" | "run" => {
            let checked = check(&parsed.program);
            for diagnostic in &checked.diagnostics {
                eprintln!("{}", diagnostic.render(&sources));
                if diagnostic.severity == ct_diagnostics::Severity::Error {
                    has_errors = true;
                }
            }
            if has_errors {
                return ExitCode::FAILURE;
            }
            if !verify(&checked.tir) {
                eprintln!("error[CT3999]: TIR-H verification failed");
                return ExitCode::FAILURE;
            }

            let destination = path_buf.with_extension("");
            let executable = if mode == "build" {
                destination.clone()
            } else {
                std::env::temp_dir().join(format!("ct-{}", std::process::id()))
            };
            if let Err(error) = compile_native(&checked.tir, &executable) {
                eprintln!("ct: {error}");
                return ExitCode::FAILURE;
            }

            if mode == "build" {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mut permissions = fs::metadata(&destination).unwrap().permissions();
                    permissions.set_mode(0o755);
                    let _ = fs::set_permissions(&destination, permissions);
                }
                println!("built {}", destination.display());
            } else {
                let status = std::process::Command::new(&executable).status();
                let _ = fs::remove_file(&executable);
                return match status {
                    Ok(status) if status.success() => ExitCode::SUCCESS,
                    Ok(status) => ExitCode::from(status.code().unwrap_or(1).clamp(0, 255) as u8),
                    Err(error) => {
                        eprintln!("ct: could not run executable: {error}");
                        ExitCode::FAILURE
                    }
                };
            }
        }
        _ => {
            println!(
                "parsed {} function(s) from {}",
                parsed.program.functions.len(),
                path_buf.display()
            );
        }
    }

    ExitCode::SUCCESS
}
