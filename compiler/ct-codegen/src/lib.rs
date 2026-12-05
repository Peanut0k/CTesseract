use std::fmt::Write as _;
use std::process::Command;

use ct_tir::{TirExpr, TirLiteral, TirProgram, TirStatement};
use ct_types::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendSelection {
    GccDefault,
    LlvmOptIn,
}

pub fn backend_selection(llvm_requested: bool) -> BackendSelection {
    if llvm_requested {
        BackendSelection::LlvmOptIn
    } else {
        BackendSelection::GccDefault
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    GccC,
}

pub trait NativeBackend {
    fn kind(&self) -> BackendKind;
    fn status(&self) -> &'static str;
    fn compile(&self, program: &TirProgram, output: &std::path::Path) -> Result<(), String>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct GccBackend;

impl NativeBackend for GccBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::GccC
    }

    fn status(&self) -> &'static str {
        "bootstrap GCC/C lowering only"
    }

    fn compile(&self, program: &TirProgram, output: &std::path::Path) -> Result<(), String> {
        compile_native(program, output)
    }
}

pub const fn backend_status() -> (&'static str, BackendKind) {
    (
        "bootstrap GCC/C lowering; LLVM is not implemented",
        BackendKind::GccC,
    )
}

#[derive(Debug, Clone)]
pub struct CodegenOutput {
    pub source: String,
}

pub fn generate(program: &TirProgram) -> Result<CodegenOutput, String> {
    let mut source = String::from(
        "#include <stdint.h>\n#include <stdbool.h>\n#include <stddef.h>\n#include <stdio.h>\n#include <stdarg.h>\n\nstatic char ct_string_buffer[256];\nstatic char* ct_string_from(const char* format, ...) { va_list args; va_start(args, format); vsnprintf(ct_string_buffer, sizeof(ct_string_buffer), format, args); va_end(args); return ct_string_buffer; }\n\n",
    );
    for declaration in &program.structs {
        writeln!(source, "typedef struct {{").unwrap();
        for field in &declaration.fields {
            writeln!(source, "    {};", c_declaration(&field.ty, &field.name)).unwrap();
        }
        writeln!(source, "}} {};", c_name(&declaration.name)).unwrap();
    }
    if !program.structs.is_empty() {
        source.push('\n');
    }

    for function in &program.functions {
        write!(
            source,
            "{} {}(",
            c_type(&function.return_type),
            c_name(&function.name)
        )
        .unwrap();
        for (index, parameter) in function.parameters.iter().enumerate() {
            if index > 0 {
                source.push_str(", ");
            }
            write!(source, "{}", c_declaration(&parameter.ty, &parameter.name)).unwrap();
        }
        source.push_str(") {\n");
        for statement in &function.body.statements {
            emit_statement(&mut source, statement, 1)?;
        }
        if let Some(tail) = &function.body.tail {
            let expression = emit_expr(tail)?;
            writeln!(source, "    return {expression};").unwrap();
        }
        writeln!(source, "}}").unwrap();
    }

    if let Some(main) = program
        .functions
        .iter()
        .find(|function| function.name == "main")
    {
        let ct_main = c_name("main");
        if main.return_type == Type::I32 {
            write!(
                source,
                "\nint main(void) {{\n    return (int){ct_main}();\n}}\n"
            )
            .unwrap();
        } else {
            write!(
                source,
                "\nint main(void) {{\n    {ct_main}();\n    return 0;\n}}\n"
            )
            .unwrap();
        }
    }
    Ok(CodegenOutput { source })
}

pub fn compile_native(program: &TirProgram, output: &std::path::Path) -> Result<(), String> {
    let generated = generate(program)?;
    let directory = output.parent().unwrap_or(std::path::Path::new("."));
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let c_path = output.with_extension("ct.c");
    std::fs::write(&c_path, generated.source).map_err(|error| error.to_string())?;
    let status = Command::new("gcc")
        .arg("-std=c11")
        .arg("-O0")
        .arg("-o")
        .arg(output)
        .arg(&c_path)
        .status()
        .map_err(|error| format!("could not run gcc: {error}"))?;
    let success = status.success();
    let _ = std::fs::remove_file(&c_path);
    if !success {
        return Err("native compilation failed".into());
    }
    Ok(())
}

fn emit_statement(
    source: &mut String,
    statement: &TirStatement,
    indent: usize,
) -> Result<(), String> {
    let pad = "  ".repeat(indent);
    match statement {
        TirStatement::Let(binding) => {
            let value = emit_expr(&binding.value)?;
            writeln!(
                source,
                "{pad}{} = {value};",
                c_declaration(&binding.ty, &binding.name)
            )
            .unwrap();
        }
        TirStatement::Const {
            name, ty, value, ..
        } => {
            let value = emit_expr(value)?;
            writeln!(source, "{pad}const {} = {value};", c_declaration(ty, name)).unwrap();
        }
        TirStatement::Return { value, .. } => {
            if let Some(value) = value {
                writeln!(source, "{pad}return {};", emit_expr(value)?).unwrap();
            } else {
                writeln!(source, "{pad}return;").unwrap();
            }
        }
        TirStatement::Expression { value, .. } => {
            writeln!(source, "{pad}{};", emit_expr(value)?).unwrap();
        }
        TirStatement::Block(block) => {
            writeln!(source, "{pad}{{").unwrap();
            for statement in &block.statements {
                emit_statement(source, statement, indent + 1)?;
            }
            if let Some(tail) = &block.tail {
                writeln!(source, "{}{};", "  ".repeat(indent + 1), emit_expr(tail)?).unwrap();
            }
            writeln!(source, "{pad}}}").unwrap();
        }
        TirStatement::Break(_) => writeln!(source, "{pad}break;").unwrap(),
        TirStatement::Continue(_) => writeln!(source, "{pad}continue;").unwrap(),
        TirStatement::If {
            condition,
            then_block,
            else_block,
            ..
        } => {
            writeln!(source, "{pad}if ({}) {{", emit_expr(condition)?).unwrap();
            for statement in &then_block.statements {
                emit_statement(source, statement, indent + 1)?;
            }
            if let Some(tail) = &then_block.tail {
                writeln!(source, "{}{};", "  ".repeat(indent + 1), emit_expr(tail)?).unwrap();
            }
            writeln!(source, "{pad}}}").unwrap();
            if let Some(else_block) = else_block {
                writeln!(source, "{pad}else {{").unwrap();
                for statement in &else_block.statements {
                    emit_statement(source, statement, indent + 1)?;
                }
                if let Some(tail) = &else_block.tail {
                    writeln!(source, "{}{};", "  ".repeat(indent + 1), emit_expr(tail)?).unwrap();
                }
                writeln!(source, "{pad}}}").unwrap();
            }
        }
        TirStatement::ForEach {
            variable,
            iterable,
            body,
            ..
        } => {
            let iterable_expr = emit_expr(iterable)?;
            let (element_type, length_expr) = match iterable.ty() {
                Type::Array(inner, Some(length)) => (c_type(inner), length.to_string()),
                Type::Array(inner, None) => (
                    c_type(inner),
                    format!("sizeof({iterable_expr}) / sizeof({})", c_type(inner)),
                ),
                Type::Vector(inner) => {
                    return Err(format!(
                        "native vector for-in lowering is not implemented for {}",
                        c_type(inner)
                    ));
                }
                _ => return Err("for-in iterable requires Array or Vector".into()),
            };
            let variable = c_name(variable);
            writeln!(
                source,
                "{pad}{{
{pad}  size_t ct_index = 0;
{pad}  while (ct_index < {length_expr}) {{
{pad}    {element_type} {variable} = ({iterable_expr})[ct_index];
",
            )
            .unwrap();
            for statement in &body.statements {
                emit_statement(source, statement, indent + 3)?;
            }
            writeln!(
                source,
                "{pad}    ct_index++;
{pad}  }}"
            )
            .unwrap();
        }
        TirStatement::For {
            initializer,
            condition,
            increment,
            body,
            ..
        } => {
            let init = initializer
                .as_ref()
                .map(|statement| emit_statement_to_string(statement))
                .transpose()?
                .unwrap_or_default();
            let cond = condition
                .as_ref()
                .map(emit_expr)
                .transpose()?
                .unwrap_or_else(|| "1".into());
            let inc = increment
                .as_ref()
                .map(|statement| emit_statement_to_string(statement))
                .transpose()?
                .unwrap_or_default();
            writeln!(source, "{pad}for ({}; {}; {}) {{", init, cond, inc).unwrap();
            for statement in &body.statements {
                emit_statement(source, statement, indent + 1)?;
            }
            if let Some(tail) = &body.tail {
                writeln!(source, "{}{};", "  ".repeat(indent + 1), emit_expr(tail)?).unwrap();
            }
            writeln!(source, "{pad}}}").unwrap();
        }
        TirStatement::While {
            condition, body, ..
        } => {
            writeln!(source, "{pad}while ({}) {{", emit_expr(condition)?).unwrap();
            for statement in &body.statements {
                emit_statement(source, statement, indent + 1)?;
            }
            if let Some(tail) = &body.tail {
                writeln!(source, "{}{};", "  ".repeat(indent + 1), emit_expr(tail)?).unwrap();
            }
            writeln!(source, "{pad}}}").unwrap();
        }
        TirStatement::Loop { body, .. } => {
            writeln!(source, "{pad}for (;;) {{").unwrap();
            for statement in &body.statements {
                emit_statement(source, statement, indent + 1)?;
            }
            if let Some(tail) = &body.tail {
                writeln!(source, "{}{};", "  ".repeat(indent + 1), emit_expr(tail)?).unwrap();
            }
            writeln!(source, "{pad}}}").unwrap();
        }
        TirStatement::AssignMember {
            object,
            name,
            value,
            ..
        } => {
            writeln!(
                source,
                "{pad}({}).{} = {};",
                emit_expr(object)?,
                c_name(name),
                emit_expr(value)?
            )
            .unwrap();
        }
        TirStatement::CompoundAssign {
            name,
            operator,
            value,
            ..
        } => {
            let operator = match operator.as_str() {
                "Add" => "+=",
                "Subtract" => "-=",
                "Multiply" => "*=",
                "Divide" => "/=",
                "Remainder" => "%=",
                other => return Err(format!("unsupported compound assignment: {other}")),
            };
            writeln!(
                source,
                "{pad}{} {operator} {};",
                c_name(name),
                emit_expr(value)?
            )
            .unwrap();
        }
        TirStatement::Assign { name, value, .. } => {
            writeln!(source, "{pad}{} = {};", c_name(name), emit_expr(value)?).unwrap();
        }
    }
    Ok(())
}

fn emit_statement_to_string(statement: &TirStatement) -> Result<String, String> {
    match statement {
        TirStatement::Let(binding) => Ok(format!(
            "{} = {}",
            c_declaration(&binding.ty, &binding.name),
            emit_expr(&binding.value)?
        )),
        TirStatement::Assign { name, value, .. } => {
            Ok(format!("{} = {}", c_name(name), emit_expr(value)?))
        }
        TirStatement::AssignMember {
            object,
            name,
            value,
            ..
        } => Ok(format!(
            "({}).{} = {}",
            emit_expr(object)?,
            c_name(name),
            emit_expr(value)?
        )),
        TirStatement::CompoundAssign {
            name,
            operator,
            value,
            ..
        } => {
            let operator = match operator.as_str() {
                "Add" => "+=",
                "Subtract" => "-=",
                "Multiply" => "*=",
                "Divide" => "/=",
                "Remainder" => "%=",
                other => return Err(format!("unsupported compound assignment: {other}")),
            };
            Ok(format!("{} {operator} {}", c_name(name), emit_expr(value)?))
        }
        _ => Err("for-loop header only supports let, assignment, and compound assignment".into()),
    }
}

fn emit_expr(expression: &TirExpr) -> Result<String, String> {
    match expression {
        TirExpr::Literal { value, .. } => Ok(match value {
            TirLiteral::Integer(value) => value.clone(),
            TirLiteral::Float(value) => value.clone(),
            TirLiteral::Boolean(value) => {
                if *value {
                    "true".into()
                } else {
                    "false".into()
                }
            }
            TirLiteral::String(value) => format!("\"{}\"", escape_c_string(value)),
        }),
        TirExpr::Name { name, .. } => Ok(c_name(name)),
        TirExpr::Try { operand, .. } => Err(format!(
            "native lowering does not yet implement propagation for {}",
            emit_expr(operand)?
        )),
        TirExpr::Unary {
            operator, operand, ..
        } => Ok(format!("({operator}{})", emit_expr(operand)?)),
        TirExpr::Binary {
            left,
            operator,
            right,
            ..
        } => {
            let operator = match operator.as_str() {
                "Add" => "+",
                "Subtract" => "-",
                "Multiply" => "*",
                "Divide" => "/",
                "Remainder" => "%",
                "Equal" => "==",
                "NotEqual" => "!=",
                "Less" => "<",
                "LessEqual" => "<=",
                "Greater" => ">",
                "GreaterEqual" => ">=",
                "LogicalAnd" => "&&",
                "LogicalOr" => "||",
                "BitAnd" => "&",
                "BitOr" => "|",
                "BitXor" => "^",
                "ShiftLeft" => "<<",
                "ShiftRight" => ">>",
                other => return Err(format!("unsupported operator for native lowering: {other}")),
            };
            Ok(format!(
                "({} {operator} {})",
                emit_expr(left)?,
                emit_expr(right)?
            ))
        }
        TirExpr::Call {
            callee, arguments, ..
        } => {
            let callee_name = match callee.as_ref() {
                TirExpr::Name { name, .. } => name.as_str(),
                _ => return Err("only direct native calls are supported".into()),
            };
            if callee_name == "print" || callee_name == "println" {
                let mut format = String::new();
                let mut emitted = Vec::new();
                for argument in arguments {
                    format.push_str(match argument.ty() {
                        Type::String => "%s",
                        Type::F32 | Type::F64 => "%g",
                        Type::Bool => "%d",
                        Type::I8 | Type::I16 | Type::I32 => "%d",
                        Type::I64 | Type::I128 => "%lld",
                        Type::U8 | Type::U16 | Type::U32 => "%u",
                        Type::U64 | Type::U128 => "%llu",
                        _ => return Err(format!("{callee_name} cannot format this type")),
                    });
                    emitted.push(emit_expr(argument)?);
                }
                if callee_name == "println" {
                    format.push_str("\\n");
                }
                if emitted.is_empty() {
                    return Ok(format!("printf(\"{format}\")"));
                }
                return Ok(format!("printf(\"{format}\", {})", emitted.join(", ")));
            }
            if callee_name == "String" {
                if arguments.len() != 1 {
                    return Err("String conversion expects exactly one argument".into());
                }
                let argument = emit_expr(&arguments[0])?;
                let format = match arguments[0].ty() {
                    Type::String => "%s",
                    Type::Bool => "%d",
                    Type::I8 | Type::I16 | Type::I32 => "%d",
                    Type::I64 | Type::I128 => "%lld",
                    Type::U8 | Type::U16 | Type::U32 => "%u",
                    Type::U64 | Type::U128 => "%llu",
                    Type::F32 | Type::F64 => "%g",
                    _ => return Err("String conversion supports primitive values only".into()),
                };
                return Ok(format!("ct_string_from(\"{format}\", {argument})"));
            }
            let callee = c_name(callee_name);
            let arguments: Result<Vec<_>, _> = arguments.iter().map(emit_expr).collect();
            Ok(format!("{callee}({})", arguments?.join(", ")))
        }
        TirExpr::ArrayLiteral { elements, ty, .. } => {
            let mut emitted = Vec::new();
            for element in elements {
                emitted.push(emit_expr(element)?);
            }
            match ty {
                Type::Array(inner, Some(length)) => Ok(format!(
                    "({}[{length}]){{{}}}",
                    c_type(inner),
                    emitted.join(", ")
                )),
                _ => Ok(format!("{{{}}}", emitted.join(", "))),
            }
        }
        TirExpr::Index { object, index, .. } => {
            let object_expr = emit_expr(object)?;
            let index_expr = emit_expr(index)?;
            if let Type::Array(_, Some(length)) = object.ty() {
                Ok(format!(
                    "((({index_expr}) >= 0 && ({index_expr}) < {length}) ? ({object_expr})[({index_expr})] : (abort(), 0))"
                ))
            } else {
                Ok(format!("({object_expr})[({index_expr})]"))
            }
        }
        TirExpr::Match {
            scrutinee, arms, ..
        } => {
            let scrutinee = emit_expr(scrutinee)?;
            let mut fallback: Option<String> = None;
            let mut result = None;
            for arm in arms.iter().rev() {
                let body = emit_expr(&arm.body)?;
                match &arm.pattern {
                    ct_tir::TirMatchPattern::Wildcard => {
                        if let Some(guard) = arm.guard.as_ref() {
                            let guard = emit_expr(guard)?;
                            fallback = Some(format!("(({}) ? {} : 0)", guard, body));
                        } else {
                            fallback = Some(body.clone());
                        }
                    }
                    ct_tir::TirMatchPattern::Literal(literal) => {
                        let pattern = match literal {
                            ct_tir::TirLiteral::Integer(v) => v.clone(),
                            ct_tir::TirLiteral::Float(v) => v.clone(),
                            ct_tir::TirLiteral::String(v) => format!("\"{}\"", escape_c_string(v)),
                            ct_tir::TirLiteral::Boolean(v) => {
                                if *v { "true" } else { "false" }.to_string()
                            }
                        };
                        let condition = if let Some(guard) = arm.guard.as_ref() {
                            let guard = emit_expr(guard)?;
                            format!("(({}) == ({pattern}) && ({}))", scrutinee, guard)
                        } else {
                            format!("(({}) == ({pattern}))", scrutinee)
                        };
                        result = Some(match result.take() {
                            Some(next) => format!("({condition} ? {body} : {next})"),
                            None => format!(
                                "({condition} ? {body} : {})",
                                fallback.clone().unwrap_or_else(|| "0".to_string())
                            ),
                        });
                    }
                    ct_tir::TirMatchPattern::Binding(_) => {
                        fallback = Some(body.clone());
                    }
                    ct_tir::TirMatchPattern::EnumVariant {
                        enum_name, variant, ..
                    } => {
                        let constant = c_name(variant);
                        let guard = arm.guard.as_ref().map(emit_expr).transpose()?;
                        let condition = if let Some(guard) = guard {
                            format!("(({scrutinee}) == {constant} && ({guard}))")
                        } else {
                            format!("(({scrutinee}) == {constant})")
                        };
                        let _ = enum_name;
                        result = Some(match result.take() {
                            Some(next) => format!("({condition} ? {body} : {next})"),
                            None => format!(
                                "({condition} ? {body} : {})",
                                fallback.clone().unwrap_or_else(|| "0".to_string())
                            ),
                        });
                    }
                }
            }
            result
                .or(fallback)
                .ok_or_else(|| "match has no lowering".to_string())
        }
        TirExpr::Member { object, name, .. } => {
            Ok(format!("({}).{}", emit_expr(object)?, c_name(name)))
        }
        TirExpr::StructLiteral { name, fields, .. } => {
            let mut output = format!("({}){{", c_name(name));
            for (index, (field_name, field_value)) in fields.iter().enumerate() {
                if index > 0 {
                    output.push_str(", ");
                }
                output.push_str(&format!(
                    ".{} = {}",
                    c_name(field_name),
                    emit_expr(field_value)?
                ));
            }
            output.push('}');
            Ok(output)
        }
    }
}

fn c_declaration(ty: &Type, name: &str) -> String {
    match ty {
        Type::Array(inner, Some(length)) => format!("{} {}[{length}]", c_type(inner), c_name(name)),
        Type::Array(inner, None) => format!("{}* {}", c_type(inner), c_name(name)),
        _ => format!("{} {}", c_type(ty), c_name(name)),
    }
}

fn c_type(ty: &Type) -> String {
    match ty {
        Type::Void => "void".into(),
        Type::Bool => "bool".into(),
        Type::I8 => "int8_t".into(),
        Type::I16 => "int16_t".into(),
        Type::I32 => "int32_t".into(),
        Type::I64 => "int64_t".into(),
        Type::I128 => "__int128".into(),
        Type::U8 => "uint8_t".into(),
        Type::U16 => "uint16_t".into(),
        Type::U32 => "uint32_t".into(),
        Type::U64 => "uint64_t".into(),
        Type::U128 => "unsigned __int128".into(),
        Type::F32 => "float".into(),
        Type::F64 => "double".into(),
        Type::String => "const char*".into(),
        Type::Array(inner, _) => c_type(inner),
        Type::Vector(inner) => format!("{}*", c_type(inner)),
        Type::Optional(inner) => format!("struct_ct_optional_{}", c_name(&format!("{:?}", inner))),
        Type::Result(ok, err) => format!(
            "struct_ct_result_{}_{}",
            c_name(&format!("{:?}", ok)),
            c_name(&format!("{:?}", err))
        ),
        Type::Named(name) => c_name(name),
        Type::Never => "void".into(),
        _ => "void".into(),
    }
}

fn c_name(name: &str) -> String {
    let mut output = String::from("ct_");
    for character in name.chars() {
        if character.is_ascii_alphanumeric() || character == '_' {
            output.push(character);
        } else {
            output.push('_');
        }
    }
    output
}

fn escape_c_string(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        match character {
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            other => escaped.push(other),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_selection_is_explicit() {
        assert_eq!(backend_selection(false), BackendSelection::GccDefault);
        assert_eq!(backend_selection(true), BackendSelection::LlvmOptIn);
    }

    #[test]
    fn gcc_backend_is_explicit_bootstrap() {
        let backend = GccBackend;
        assert_eq!(backend.kind(), BackendKind::GccC);
        assert!(backend.status().contains("bootstrap"));
    }

    #[test]
    fn escapes_c_strings() {
        assert_eq!(escape_c_string("a\nb"), "a\\nb");
    }
}
