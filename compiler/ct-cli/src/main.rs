use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use ct_build::{Manifest, write_default};
use ct_codegen::compile_native;
use ct_diagnostics::Severity;
use ct_parser::parse;
use ct_semantics::check;
use ct_source::{SourceCache, SourceMap};
use ct_tir::verify;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!(
            "usage: ct <check|build|run|llvm-build|llvm-ir|test|fmt|doc|new|init|clean|release-check> [path]"
        );
        return ExitCode::from(2);
    }

    match args[0].as_str() {
        "check" => source_action(
            &args
                .get(1)
                .cloned()
                .map_or_else(project_entry, PathBuf::from),
            "check",
        ),
        "build" => source_action(
            &args
                .get(1)
                .cloned()
                .map_or_else(project_entry, PathBuf::from),
            "build",
        ),
        "llvm-ir" => llvm_ir_action(
            &args
                .get(1)
                .cloned()
                .map_or_else(project_entry, PathBuf::from),
        ),
        "llvm-build" => llvm_build_action(
            &args
                .get(1)
                .cloned()
                .map_or_else(project_entry, PathBuf::from),
        ),
        "run" => source_action(
            &args
                .get(1)
                .cloned()
                .map_or_else(project_entry, PathBuf::from),
            "run",
        ),
        "new" => init_project(args.get(1).map(String::as_str).unwrap_or("hello")),
        "init" => init_project("."),
        "test" => test_action(
            args.get(1)
                .map_or_else(|| PathBuf::from("tests"), PathBuf::from),
        ),
        "fmt" => fmt_action(
            args.get(1)
                .map_or_else(|| PathBuf::from("."), PathBuf::from),
        ),
        "doc" => doc_action(args.get(1).map_or_else(project_entry, PathBuf::from)),
        "release-check" => release_check_action(),
        "clean" => clean_action(
            args.get(1)
                .map_or_else(|| PathBuf::from("."), PathBuf::from),
        ),
        _ => source_action(&PathBuf::from(&args[0]), "parse"),
    }
}

fn project_entry() -> PathBuf {
    if Path::new("ct.toml").is_file() {
        if let Ok(manifest) = Manifest::load("ct.toml") {
            return manifest.entry(".");
        }
    }
    PathBuf::from("src/main.ct")
}

fn init_project(name: &str) -> ExitCode {
    let project = if name == "." {
        PathBuf::from(".")
    } else {
        PathBuf::from(name)
    };
    let package_name = project
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or(name);
    match write_default(&project, package_name) {
        Ok(()) => {
            println!("initialized project {}", project.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("ct: {error}");
            ExitCode::FAILURE
        }
    }
}

fn llvm_ir_action(path: &Path) -> ExitCode {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("ct: {error}");
            return ExitCode::from(2);
        }
    };
    let mut sources = SourceMap::new();
    let file_id = sources.add(path.to_path_buf(), source.clone());
    let parsed = parse(file_id, &source);
    if parsed
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        for diagnostic in parsed.diagnostics {
            eprintln!("{}", diagnostic.render(&sources));
        }
        return ExitCode::FAILURE;
    }
    let checked = check(&parsed.program);
    if checked
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        for diagnostic in checked.diagnostics {
            eprintln!("{}", diagnostic.render(&sources));
        }
        return ExitCode::FAILURE;
    }
    match ct_llvm::generate(&checked.tir) {
        Ok(output) => {
            print!("{}", output.ir);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("ct: LLVM lowering: {error}");
            ExitCode::FAILURE
        }
    }
}

fn llvm_build_action(path: &Path) -> ExitCode {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("ct: {error}");
            return ExitCode::from(2);
        }
    };
    let mut sources = SourceMap::new();
    let file_id = sources.add(path.to_path_buf(), source.clone());
    let parsed = parse(file_id, &source);
    if parsed
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        return ExitCode::FAILURE;
    }
    let checked = check(&parsed.program);
    if checked
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        return ExitCode::FAILURE;
    }
    let output = path.with_extension("");
    match ct_llvm::compile_native(&checked.tir, &output) {
        Ok(()) => {
            println!("built {}", output.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("ct: LLVM build: {error}");
            ExitCode::FAILURE
        }
    }
}

fn source_action(path: &Path, mode: &str) -> ExitCode {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("ct: could not read {}: {error}", path.display());
            return ExitCode::from(2);
        }
    };
    let mut source_cache = SourceCache::default();
    let cached = source_cache.get(path, source.clone());
    let was_changed =
        source_cache.lookup(path).is_some() && source_cache.is_changed(path, source.as_ref());
    if was_changed {
        eprintln!("ct: source fingerprint changed: {}", path.display());
    }
    let source = cached.text.as_ref();
    let mut sources = SourceMap::new();
    let file_id = sources.add(path.to_path_buf(), source);
    let parsed = parse(file_id, source);
    for diagnostic in &parsed.diagnostics {
        eprintln!("{}", diagnostic.render(&sources));
    }
    if parsed
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        return ExitCode::FAILURE;
    }

    if mode == "parse" {
        println!(
            "parsed {} function(s) from {}",
            parsed.program.functions.len(),
            path.display()
        );
        return ExitCode::SUCCESS;
    }

    let checked = check(&parsed.program);
    for diagnostic in &checked.diagnostics {
        eprintln!("{}", diagnostic.render(&sources));
    }
    if checked
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        return ExitCode::FAILURE;
    }
    if !verify(&checked.tir) {
        eprintln!("error[CT3999]: TIR-H verification failed");
        return ExitCode::FAILURE;
    }

    if mode == "check" {
        println!(
            "checked {} function(s) in {}",
            checked.tir.functions.len(),
            path.display()
        );
        return ExitCode::SUCCESS;
    }

    let destination = path.with_extension("");
    let executable = if mode == "build" {
        destination.clone()
    } else {
        env::temp_dir().join(format!("ct-{}", std::process::id()))
    };
    if let Err(error) = compile_native(&checked.tir, &executable) {
        eprintln!("ct: {error}");
        return ExitCode::FAILURE;
    }

    if mode == "build" {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(mut permissions) =
                fs::metadata(&destination).map(|metadata| metadata.permissions())
            {
                permissions.set_mode(0o755);
                let _ = fs::set_permissions(&destination, permissions);
            }
        }
        println!("built {}", destination.display());
        ExitCode::SUCCESS
    } else {
        match Command::new(&executable).status() {
            Ok(status) => {
                let _ = fs::remove_file(&executable);
                if status.success() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(status.code().unwrap_or(1).clamp(0, 255) as u8)
                }
            }
            Err(error) => {
                let _ = fs::remove_file(&executable);
                eprintln!("ct: could not run executable: {error}");
                ExitCode::FAILURE
            }
        }
    }
}

fn release_check_action() -> ExitCode {
    if Command::new("gcc").arg("--version").output().is_err() {
        eprintln!("ct: release check failed: gcc is unavailable");
        return ExitCode::from(1);
    }
    let conformance = test_action(PathBuf::from("tests/conformance"));
    if conformance != ExitCode::SUCCESS {
        eprintln!("ct: release check failed: conformance suite");
        return ExitCode::FAILURE;
    }
    let diagnostics = diagnostic_action(PathBuf::from("tests/diagnostics"));
    if diagnostics != ExitCode::SUCCESS {
        eprintln!("ct: release check failed: negative diagnostics");
        return ExitCode::FAILURE;
    }
    let smoke = source_action(&PathBuf::from("examples/hello.ct"), "run");
    if smoke != ExitCode::SUCCESS {
        eprintln!("ct: release check failed: native smoke run");
        return ExitCode::FAILURE;
    }
    println!("ct: bootstrap v1 release gate passed");
    println!("ct: GCC/C backend is the supported default native backend");
    println!("ct: LLVM is opt-in through llvm-ir/llvm-build and remains under verification");
    println!("ct: LLVM and stable normative ABI remain unimplemented");
    ExitCode::SUCCESS
}

fn diagnostic_action(root: PathBuf) -> ExitCode {
    let tests = ct_test::discover_tests(&root);
    if tests.is_empty() {
        eprintln!("ct: no diagnostic fixtures found in {}", root.display());
        return ExitCode::FAILURE;
    }
    let mut failures = 0;
    for test in tests {
        let source = match fs::read_to_string(&test) {
            Ok(source) => source,
            Err(error) => {
                eprintln!("ct: {}: {error}", test.display());
                failures += 1;
                continue;
            }
        };
        let mut sources = SourceMap::new();
        let file_id = sources.add(test.clone(), source.clone());
        let parsed = parse(file_id, &source);
        let checked = if parsed
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != Severity::Error)
        {
            Some(check(&parsed.program))
        } else {
            None
        };
        let has_error = parsed
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
            || checked.as_ref().is_some_and(|output| {
                output
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.severity == Severity::Error)
            });
        if has_error {
            println!("negative ok {}", test.display());
        } else {
            eprintln!(
                "ct: diagnostic fixture unexpectedly passed: {}",
                test.display()
            );
            failures += 1;
        }
    }
    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn test_action(root: PathBuf) -> ExitCode {
    let tests = ct_test::discover_tests(&root);
    if tests.is_empty() {
        println!("no CT tests found in {}", root.display());
        return ExitCode::SUCCESS;
    }
    let mut failures = 0;
    for test in tests {
        let source = match fs::read_to_string(&test) {
            Ok(source) => source,
            Err(error) => {
                eprintln!("ct: {}: {error}", test.display());
                failures += 1;
                continue;
            }
        };
        let mut sources = SourceMap::new();
        let file_id = sources.add(test.clone(), source.clone());
        let parsed = parse(file_id, &source);
        if parsed
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
        {
            for diagnostic in parsed.diagnostics {
                eprintln!("{}", diagnostic.render(&sources));
            }
            failures += 1;
        } else {
            let checked = check(&parsed.program);
            if checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.severity == Severity::Error)
            {
                for diagnostic in checked.diagnostics {
                    eprintln!("{}", diagnostic.render(&sources));
                }
                failures += 1;
            } else if verify(&checked.tir) {
                println!("ok {}", test.display());
            } else {
                eprintln!("ct: TIR-H verification failed: {}", test.display());
                failures += 1;
            }
        }
    }
    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn fmt_action(root: PathBuf) -> ExitCode {
    if root.is_file() {
        return if ct_fmt::format_file(&root).is_ok() {
            println!("formatted {}", root.display());
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let mut failures = 0;
    let mut changed = 0;
    format_tree(&root, &mut changed, &mut failures);
    println!("formatted {changed} file(s)");
    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn format_tree(root: &Path, changed: &mut usize, failures: &mut usize) {
    let Ok(entries) = fs::read_dir(root) else {
        *failures += 1;
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            format_tree(&path, changed, failures);
        } else if path.extension().is_some_and(|extension| extension == "ct") {
            match ct_fmt::format_file(&path) {
                Ok(true) => *changed += 1,
                Ok(false) => {}
                Err(error) => {
                    eprintln!("ct: {}: {error}", path.display());
                    *failures += 1;
                }
            }
        }
    }
}

fn doc_action(source: PathBuf) -> ExitCode {
    let output = PathBuf::from("build/doc");
    match ct_doc::generate(&source, &output) {
        Ok(()) => {
            println!("generated documentation in {}", output.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("ct: {error}");
            ExitCode::FAILURE
        }
    }
}

fn clean_action(root: PathBuf) -> ExitCode {
    let build = root.join("build");
    match fs::remove_dir_all(&build) {
        Ok(()) => {
            println!("cleaned {}", build.display());
            ExitCode::SUCCESS
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ct: {error}");
            ExitCode::FAILURE
        }
    }
}
