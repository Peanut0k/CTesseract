use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use ct_tir::{TirExpr, TirLiteral, TirProgram, TirStatement};
use ct_types::Type;

#[derive(Debug, Clone, PartialEq)]
pub struct LlvmOutput {
    pub ir: String,
}

pub fn backend_status() -> &'static str {
    "LLVM IR text backend bootstrap"
}

pub fn generate(program: &TirProgram) -> Result<LlvmOutput, String> {
    let mut ir = String::from(
        "; ModuleID = 'ct'\nsource_filename = \"ct\"\n\ntarget triple = \"x86_64-pc-linux-gnu\"\n\n",
    );

    for function in &program.functions {
        let return_type = llvm_type(&function.return_type)?;
        write!(
            &mut ir,
            "define {return_type} @{}() {{\nentry:\n",
            c_symbol(&function.name)
        )
        .unwrap();
        for statement in &function.body.statements {
            emit_statement(&mut ir, statement)?;
        }
        if let Some(tail) = &function.body.tail {
            let expression = emit_expr(tail)?;
            writeln!(&mut ir, "  ret {return_type} {expression}").unwrap();
        } else {
            match function.return_type {
                Type::Void => writeln!(&mut ir, "  ret void").unwrap(),
                _ => {
                    return Err(format!(
                        "function '{}' lacks a valid tail expression",
                        function.name
                    ));
                }
            }
        }
        writeln!(&mut ir, "}}").unwrap();
    }

    Ok(LlvmOutput { ir })
}

pub fn verify_native_tools() -> Result<(), String> {
    match Command::new("clang").arg("--version").output() {
        Ok(output) if output.status.success() => Ok(()),
        Ok(_) => Err("LLVM verification unavailable: clang returned non-zero".into()),
        Err(error) => Err(format!(
            "LLVM verification unavailable: clang not found ({error})"
        )),
    }
}

pub fn compile_native(program: &TirProgram, output: &Path) -> Result<(), String> {
    let generated = generate(program)?;
    let ir_path = output.with_extension("ll");
    std::fs::write(&ir_path, generated.ir).map_err(|error| error.to_string())?;

    verify_native_tools()?;
    let clang = Command::new("clang")
        .arg("-x")
        .arg("ir")
        .arg("-O0")
        .arg("-o")
        .arg(output)
        .arg(&ir_path)
        .status()
        .map_err(|error| format!("could not run clang: {error}"))?;

    if !clang.success() {
        let _ = std::fs::remove_file(&ir_path);
        return Err("LLVM native compilation failed".into());
    }
    let _ = std::fs::remove_file(&ir_path);
    Ok(())
}

fn emit_statement(ir: &mut String, statement: &TirStatement) -> Result<(), String> {
    match statement {
        TirStatement::Let(binding) => {
            let ty = llvm_type(&binding.ty)?;
            let value = emit_expr(&binding.value)?;
            writeln!(ir, "  ; let {} = {} {}", c_symbol(&binding.name), ty, value).unwrap();
        }
        TirStatement::Const {
            name, ty, value, ..
        } => {
            let ty = llvm_type(ty)?;
            let value = emit_expr(value)?;
            writeln!(ir, "  ; const {} = {} {}", c_symbol(name), ty, value).unwrap();
        }
        TirStatement::Return { value, .. } => {
            if let Some(value) = value {
                let ty = llvm_type(value.ty())?;
                let value = emit_expr(value)?;
                writeln!(ir, "  ret {ty} {value}").unwrap();
            } else {
                writeln!(ir, "  ret void").unwrap();
            }
        }
        TirStatement::Expression { value, .. } => {
            let _ = emit_expr(value)?;
        }
        TirStatement::ForEach { .. } => {
            return Err("LLVM collection for-in lowering is not implemented".into());
        }
        TirStatement::If { .. }
        | TirStatement::While { .. }
        | TirStatement::For { .. }
        | TirStatement::Loop { .. } => {
            return Err("LLVM control-flow lowering is not implemented for this block".into());
        }
        TirStatement::Assign { .. }
        | TirStatement::CompoundAssign { .. }
        | TirStatement::AssignMember { .. }
        | TirStatement::Block(_)
        | TirStatement::Break(_)
        | TirStatement::Continue(_) => {
            return Err("unsupported TIR statement in LLVM bootstrap lowering".into());
        }
    }
    Ok(())
}

fn emit_expr(expression: &TirExpr) -> Result<String, String> {
    match expression {
        TirExpr::Literal { value, .. } => match value {
            TirLiteral::Integer(value) => Ok(value.clone()),
            TirLiteral::Float(value) => Ok(value.clone()),
            TirLiteral::Boolean(value) => Ok(if *value { "1" } else { "0" }.into()),
            TirLiteral::String(value) => Err(format!(
                "LLVM string literal lowering is not implemented: {value}"
            )),
        },
        TirExpr::Binary {
            left,
            operator,
            right,
            ty,
            ..
        } => {
            let left = emit_expr(left)?;
            let right = emit_expr(right)?;
            let op = match operator.as_str() {
                "Add" => "add",
                "Subtract" => "sub",
                "Multiply" => "mul",
                "Divide" => "sdiv",
                "Remainder" => "srem",
                other => return Err(format!("unsupported LLVM binary operator: {other}")),
            };
            let ty = llvm_type(ty)?;
            Ok(format!("({op} {ty} {left}, {right})"))
        }
        _ => Err("unsupported TIR expression in LLVM bootstrap lowering".into()),
    }
}

fn llvm_type(ty: &Type) -> Result<String, String> {
    Ok(match ty {
        Type::Void => "void".into(),
        Type::Bool => "i1".into(),
        Type::I8 | Type::U8 => "i8".into(),
        Type::I16 | Type::U16 => "i16".into(),
        Type::I32 | Type::U32 => "i32".into(),
        Type::I64 | Type::U64 => "i64".into(),
        Type::F32 => "float".into(),
        Type::F64 => "double".into(),
        other => return Err(format!("unsupported LLVM type: {other:?}")),
    })
}

fn c_symbol(name: &str) -> String {
    name.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ct_source::Span;
    use ct_tir::{TirBlock, TirFunction, TirProgram};
    use ct_types::Type;

    #[test]
    fn emits_llvm_integer_function() {
        let program = TirProgram {
            abi: Default::default(),
            structs: vec![],
            constructors: vec![],
            destructors: vec![],
            functions: vec![TirFunction {
                lifetimes: Vec::new(),
                monomorphization: None,
                task: ct_tir::TaskMetadata::default(),
                name: "answer".into(),
                parameters: vec![],
                return_type: Type::I32,
                body: TirBlock {
                    statements: vec![],
                    tail: Some(TirExpr::Literal {
                        value: TirLiteral::Integer("42".into()),
                        ty: Type::I32,
                        span: Span::empty(ct_source::FileId(0), 0),
                    }),
                    ty: Type::I32,
                    span: Span::empty(ct_source::FileId(0), 0),
                },
                span: Span::empty(ct_source::FileId(0), 0),
            }],
        };
        let output = generate(&program).unwrap();
        assert!(output.ir.contains("define i32 @answer()"));
        assert!(output.ir.contains("ret i32 42"));
    }
}
