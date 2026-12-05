use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use ct_tir::{TirBlock, TirExpr, TirLiteral, TirProgram, TirStatement};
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

    if program.functions.iter().any(|function| function.body.statements.iter().any(|statement| matches!(statement, TirStatement::Expression { value: TirExpr::Call { callee, .. }, .. } if matches!(callee.as_ref(), TirExpr::Name { name, .. } if name == "println")))) {
        writeln!(&mut ir, "declare void @println_i32(i32)
").unwrap();
    }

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
        let has_explicit_return = function
            .body
            .statements
            .iter()
            .any(|statement| matches!(statement, TirStatement::Return { .. }));
        if let Some(tail) = &function.body.tail {
            let expression = emit_expr(tail)?;
            writeln!(&mut ir, "  ret {return_type} {expression}").unwrap();
        } else if !has_explicit_return {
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

pub fn compile_native(program: &TirProgram, output: &Path) -> Result<(), String> {
    let generated = generate(program)?;
    let ir_path = output.with_extension("ll");
    std::fs::write(&ir_path, generated.ir).map_err(|error| error.to_string())?;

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
            writeln!(
                ir,
                "  %{name} = alloca {ty}",
                name = c_symbol(&binding.name)
            )
            .unwrap();
            writeln!(
                ir,
                "  store {ty} {value}, ptr %{name}",
                name = c_symbol(&binding.name)
            )
            .unwrap();
        }
        TirStatement::Const {
            name, ty, value, ..
        } => {
            let ty = llvm_type(ty)?;
            let value = emit_expr(value)?;
            writeln!(ir, "  %{name} = alloca {ty}", name = c_symbol(name)).unwrap();
            writeln!(
                ir,
                "  store {ty} {value}, ptr %{name}",
                name = c_symbol(name)
            )
            .unwrap();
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
            let value = emit_expr(value)?;
            writeln!(ir, "  {value}").unwrap();
        }
        TirStatement::If {
            condition,
            then_block,
            else_block,
            ..
        } => {
            let condition = emit_expr(condition)?;
            writeln!(ir, "  br i1 {condition}, label %ct_then, label %ct_else").unwrap();
            writeln!(ir, "ct_then:").unwrap();
            emit_block(ir, then_block)?;
            writeln!(ir, "  br label %ct_after").unwrap();
            writeln!(ir, "ct_else:").unwrap();
            if let Some(else_block) = else_block {
                emit_block(ir, else_block)?;
            }
            writeln!(ir, "  br label %ct_after").unwrap();
            writeln!(ir, "ct_after:").unwrap();
        }
        TirStatement::While {
            condition, body, ..
        } => {
            writeln!(ir, "  br label %ct_loop").unwrap();
            writeln!(ir, "ct_loop:").unwrap();
            let condition = emit_expr(condition)?;
            writeln!(
                ir,
                "  br i1 {condition}, label %ct_loop_body, label %ct_loop_exit"
            )
            .unwrap();
            writeln!(ir, "ct_loop_body:").unwrap();
            emit_block(ir, body)?;
            writeln!(ir, "  br label %ct_loop").unwrap();
            writeln!(ir, "ct_loop_exit:").unwrap();
        }
        TirStatement::ForEach { .. } => {
            return Err("LLVM collection for-in lowering is not implemented".into());
        }
        TirStatement::For { .. } => {
            return Err("LLVM C-style for lowering is not implemented".into());
        }
        TirStatement::Loop { .. } => {
            return Err("LLVM infinite loop lowering is not implemented".into());
        }
        TirStatement::Assign { name, value, .. } => {
            let ty = llvm_type(value.ty())?;
            let value = emit_expr(value)?;
            writeln!(
                ir,
                "  store {ty} {value}, ptr %{name}",
                name = c_symbol(name)
            )
            .unwrap();
        }
        TirStatement::CompoundAssign { .. }
        | TirStatement::AssignMember { .. }
        | TirStatement::Block(_)
        | TirStatement::Break(_)
        | TirStatement::Continue(_) => {
            return Err("unsupported TIR statement in LLVM bootstrap lowering".into());
        }
    }
    Ok(())
}

fn emit_block(ir: &mut String, block: &TirBlock) -> Result<(), String> {
    for statement in &block.statements {
        emit_statement(ir, statement)?;
    }
    if let Some(tail) = &block.tail {
        let _ = emit_expr(tail)?;
    }
    Ok(())
}

fn emit_expr(expression: &TirExpr) -> Result<String, String> {
    match expression {
        TirExpr::Literal { value, ty, .. } => match value {
            TirLiteral::Integer(value) => {
                if matches!(ty, Type::I64 | Type::U64) {
                    Ok(value.clone())
                } else {
                    Ok(value.clone())
                }
            }
            TirLiteral::Float(value) => Ok(value.clone()),
            TirLiteral::Boolean(value) => Ok(if *value { "1" } else { "0" }.into()),
            TirLiteral::String(value) => Err(format!(
                "LLVM string literal lowering is not implemented: {value}"
            )),
        },
        TirExpr::Name { name, ty, .. } => {
            let symbol = c_symbol(name);
            let ty = llvm_type(ty)?;
            Ok(format!("load {ty}, ptr %{symbol}"))
        }
        TirExpr::Call {
            callee, arguments, ..
        } => {
            let callee_name = match callee.as_ref() {
                TirExpr::Name { name, .. } => name.as_str(),
                _ => return Err("LLVM lowering supports only direct calls".into()),
            };
            if callee_name == "println" {
                if arguments.len() != 1 {
                    return Err("LLVM println expects one argument".into());
                }
                let argument = emit_expr(&arguments[0])?;
                if let TirExpr::Name { .. } = &arguments[0] {
                    let ty = "i32";
                    let name = match &arguments[0] {
                        TirExpr::Name { name, .. } => c_symbol(name),
                        _ => unreachable!(),
                    };
                    return Ok(format!(
                        "{}
  call void @println_i32(i32 load {ty}, ptr %{name})",
                        ""
                    ));
                }
                return Ok(format!("call void @println_i32(i32 {argument})"));
            }
            Err(format!("unsupported LLVM call: {callee_name}"))
        }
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
    fn emits_control_flow_labels() {
        let mut ir = String::new();
        let statement = TirStatement::If {
            condition: TirExpr::Literal {
                value: TirLiteral::Boolean(true),
                ty: Type::Bool,
                span: Span::empty(ct_source::FileId(0), 0),
            },
            then_block: TirBlock {
                statements: vec![],
                tail: None,
                ty: Type::Void,
                span: Span::empty(ct_source::FileId(0), 0),
            },
            else_block: None,
            span: Span::empty(ct_source::FileId(0), 0),
        };
        emit_statement(&mut ir, &statement).unwrap();
        assert!(ir.contains("ct_then"));
        assert!(ir.contains("ct_else"));
    }

    #[test]
    fn emits_llvm_integer_function() {
        let program = TirProgram {
            abi: Default::default(),
            structs: vec![],
            constructors: vec![],
            destructors: vec![],
            functions: vec![TirFunction {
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
