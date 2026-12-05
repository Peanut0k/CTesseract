use std::collections::HashMap;

use ct_diagnostics::Diagnostic;
use ct_ownership::OwnershipScope;
use ct_parser::{
    BinaryOperator, Expr, MatchPattern, Program, Statement, Type as AstType, UnaryOperator,
};
use ct_tir::{TirBlock, TirExpr, TirFunction, TirParameter, TirProgram, TirStatement};
use ct_types::Type;

#[derive(Debug)]
pub struct SemanticsOutput {
    pub tir: TirProgram,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn check(program: &Program) -> SemanticsOutput {
    let mut checker = Checker {
        diagnostics: Vec::new(),
        functions: HashMap::from([
            ("print".to_owned(), Type::Void),
            ("println".to_owned(), Type::Void),
            ("String".to_owned(), Type::String),
        ]),
        declared_traits: std::collections::HashSet::new(),
        declared_interfaces: std::collections::HashSet::new(),
        associated_resolver: ct_types::AssociatedTypeResolver::default(),
        declared_structs: std::collections::HashMap::new(),
    };

    let declared_traits: std::collections::HashSet<String> = program
        .traits
        .iter()
        .map(|declaration| declaration.name.clone())
        .collect();
    let declared_interfaces: std::collections::HashSet<String> = program
        .interfaces
        .iter()
        .map(|declaration| declaration.name.clone())
        .collect();

    let mut struct_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for declaration in &program.structs {
        if !struct_names.insert(declaration.name.clone()) {
            checker.diagnostics.push(Diagnostic::error(
                "CT5011",
                format!("duplicate struct '{}'", declaration.name),
                Some(declaration.span),
            ));
        }
        let mut field_names: std::collections::HashSet<String> = std::collections::HashSet::new();
        for field in &declaration.fields {
            if !field_names.insert(field.name.clone()) {
                checker.diagnostics.push(Diagnostic::error(
                    "CT5012",
                    format!(
                        "duplicate field '{}' in struct '{}'",
                        field.name, declaration.name
                    ),
                    Some(field.span),
                ));
            }
        }
    }

    for declaration in &program.structs {
        let fields = declaration
            .fields
            .iter()
            .map(|field| (field.name.clone(), ast_type(&field.ty)))
            .collect();
        checker
            .declared_structs
            .insert(declaration.name.clone(), fields);
    }

    let mut enum_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for function in &program.functions {
        let is_async = function
            .constraints
            .iter()
            .any(|constraint| constraint.contains("async"));
        if is_async {
            checker.diagnostics.push(Diagnostic::error(
                "CT6030",
                "async state-machine lowering is not implemented",
                Some(function.span),
            ));
        }
        for parameter in &function.parameters {
            let ty = ast_type(&parameter.ty);
            if matches!(ty, Type::Sendable | Type::Syncable) {
                checker.diagnostics.push(Diagnostic::error(
                    "CT6031",
                    "Send/Sync capability checks require type-identity lowering",
                    Some(parameter.span),
                ));
            }
        }
    }

    for declaration in &program.enums {
        if !enum_names.insert(declaration.name.clone()) {
            checker.diagnostics.push(Diagnostic::error(
                "CT5017",
                format!("duplicate enum '{}'", declaration.name),
                Some(declaration.span),
            ));
        }
        let mut variants: std::collections::HashSet<String> = std::collections::HashSet::new();
        for variant in &declaration.variants {
            if !variants.insert(variant.name.clone()) {
                checker.diagnostics.push(Diagnostic::error(
                    "CT5018",
                    format!(
                        "duplicate variant '{}' in enum '{}'",
                        variant.name, declaration.name
                    ),
                    Some(declaration.span),
                ));
            }
        }
    }

    let mut implementations: std::collections::HashSet<(String, String)> =
        std::collections::HashSet::new();
    for implementation in &program.impls {
        let target = format!("{:?}", implementation.target);
        let mut binding_names = std::collections::HashSet::new();
        if let Some(trait_decl) = program
            .traits
            .iter()
            .find(|declaration| declaration.name == implementation.trait_name)
        {
            for (binding_name, binding_ty) in &implementation.associated_bindings {
                if !trait_decl
                    .associated_types
                    .iter()
                    .any(|associated| associated == binding_name)
                {
                    checker.diagnostics.push(Diagnostic::error(
                        "CT5008",
                        format!(
                            "trait '{}' has no associated type '{}'",
                            implementation.trait_name, binding_name
                        ),
                        Some(implementation.span),
                    ));
                }
                if !binding_names.insert(binding_name.clone()) {
                    checker.diagnostics.push(Diagnostic::error(
                        "CT5009",
                        format!("duplicate binding for associated type '{}'", binding_name),
                        Some(implementation.span),
                    ));
                }
                let resolved = ast_type(binding_ty);
                if let Err(message) = checker.associated_resolver.bind(
                    implementation.trait_name.clone(),
                    ast_type(&implementation.target),
                    binding_name.clone(),
                    resolved,
                ) {
                    checker.diagnostics.push(Diagnostic::error(
                        "CT5010",
                        message,
                        Some(implementation.span),
                    ));
                }
            }
        }
        if !declared_traits.contains(&implementation.trait_name) {
            checker.diagnostics.push(Diagnostic::error(
                "CT5006",
                format!(
                    "unknown trait '{}' in implementation",
                    implementation.trait_name
                ),
                Some(implementation.span),
            ));
        }
        if !implementations.insert((implementation.trait_name.clone(), target.clone())) {
            checker.diagnostics.push(Diagnostic::error(
                "CT5007",
                format!(
                    "duplicate implementation of trait '{}' for {}",
                    implementation.trait_name, target
                ),
                Some(implementation.span),
            ));
        }
    }

    for function in &program.functions {
        let return_type = function.return_type.as_ref().map_or(Type::Void, ast_type);
        if checker
            .functions
            .insert(function.name.clone(), return_type)
            .is_some()
        {
            checker.diagnostics.push(Diagnostic::error(
                "CT3001",
                format!("duplicate function '{}'", function.name),
                Some(function.span),
            ));
        }
    }
    checker.declared_traits = declared_traits;
    checker.declared_interfaces = declared_interfaces;
    let mut tir = TirProgram::default();
    tir.constructors.clear();
    tir.destructors.clear();
    for declaration in &program.structs {
        let fields = declaration
            .fields
            .iter()
            .map(|field| ct_tir::TirStructField {
                name: field.name.clone(),
                ty: ast_type(&field.ty),
                span: field.span,
            })
            .collect();
        tir.structs.push(ct_tir::TirStruct {
            name: declaration.name.clone(),
            fields,
            span: declaration.span,
        });
    }
    for function in &program.functions {
        if let Some(function) = checker.check_function(function) {
            tir.functions.push(function);
        }
    }
    SemanticsOutput {
        tir,
        diagnostics: checker.diagnostics,
    }
}

struct Checker {
    diagnostics: Vec<Diagnostic>,
    functions: HashMap<String, Type>,
    declared_traits: std::collections::HashSet<String>,
    declared_interfaces: std::collections::HashSet<String>,
    declared_structs: std::collections::HashMap<String, Vec<(String, Type)>>,
    associated_resolver: ct_types::AssociatedTypeResolver,
}

impl Checker {
    fn check_function(&mut self, function: &ct_parser::Function) -> Option<TirFunction> {
        let mut scope = OwnershipScope::default();
        let mut locals = HashMap::new();
        for parameter in &function.parameters {
            if locals
                .insert(parameter.name.clone(), ast_type(&parameter.ty))
                .is_some()
            {
                self.diagnostics.push(Diagnostic::error(
                    "CT3002",
                    format!("duplicate parameter '{}'", parameter.name),
                    Some(parameter.span),
                ));
            }
            scope.declare(parameter.name.clone(), false, parameter.span);
        }
        let return_type = function.return_type.as_ref().map_or(Type::Void, ast_type);
        let mut statements = Vec::new();
        for statement in &function.body.statements {
            if let Some(statement) =
                self.check_statement(statement, &mut scope, &mut locals, &return_type)
            {
                statements.push(statement);
            }
        }
        let tail = function
            .body
            .tail
            .as_ref()
            .and_then(|expr| self.check_expr(expr, &mut scope, &locals));
        if return_type != Type::Void
            && tail.is_none()
            && !has_explicit_return(&function.body.statements)
        {
            self.diagnostics.push(Diagnostic::error(
                "CT3003",
                format!(
                    "function '{}' does not return a value of type {}",
                    function.name,
                    type_name(&return_type)
                ),
                Some(function.body.span),
            ));
        }
        for constraint in &function.constraints {
            if let Some((generic, capability)) = constraint.split_once(':') {
                let generic = generic.trim();
                let capability = capability.trim();
                if !function.type_parameters.iter().any(|name| name == generic) {
                    self.diagnostics.push(Diagnostic::error(
                        "CT5003",
                        format!("constraint refers to undeclared generic parameter '{generic}'"),
                        Some(function.span),
                    ));
                }
                let known = matches!(
                    capability,
                    "Any" | "Numeric" | "Integer" | "Signed" | "Unsigned"
                ) || self.declared_traits.contains(capability)
                    || self.declared_interfaces.contains(capability);
                if !known {
                    self.diagnostics.push(Diagnostic::error(
                        "CT5004",
                        format!("unknown generic constraint '{capability}'"),
                        Some(function.span),
                    ));
                }
            } else {
                self.diagnostics.push(Diagnostic::error(
                    "CT5005",
                    "malformed generic constraint",
                    Some(function.span),
                ));
            }
        }
        let task = if function
            .constraints
            .iter()
            .any(|constraint| constraint.contains("async"))
        {
            ct_tir::TaskMetadata {
                send: false,
                sync: false,
                async_state: ct_tir::AsyncState::Unsupported,
            }
        } else {
            ct_tir::TaskMetadata::default()
        };

        let monomorphization = if function.type_parameters.is_empty() {
            None
        } else {
            Some(ct_tir::MonomorphizationKey {
                function: function.name.clone(),
                substitutions: function
                    .type_parameters
                    .iter()
                    .map(|name| (name.clone(), Type::Generic(name.clone())))
                    .collect(),
            })
        };

        Some(TirFunction {
            lifetimes: Vec::new(),
            monomorphization,
            task,
            name: function.name.clone(),
            parameters: function
                .parameters
                .iter()
                .map(|parameter| TirParameter {
                    name: parameter.name.clone(),
                    ty: ast_type(&parameter.ty),
                    span: parameter.span,
                })
                .collect(),
            return_type: return_type.clone(),
            body: TirBlock {
                statements,
                tail,
                ty: return_type,
                span: function.body.span,
            },
            span: function.span,
        })
    }

    fn check_statement(
        &mut self,
        statement: &Statement,
        scope: &mut OwnershipScope,
        locals: &mut HashMap<String, Type>,
        return_type: &Type,
    ) -> Option<TirStatement> {
        match statement {
            Statement::Let {
                mutable,
                name,
                ty,
                value,
                span,
            } => {
                let initializer = self.check_expr(value, scope, locals)?;
                let inferred = if let Some(ty) = ty {
                    ast_type(ty)
                } else {
                    initializer.ty().clone()
                };
                if initializer.ty() != &inferred
                    && !compatible_assignment(initializer.ty(), &inferred)
                {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3004",
                        format!(
                            "cannot initialize {} with {}",
                            type_name(&inferred),
                            type_name(initializer.ty())
                        ),
                        Some(*span),
                    ));
                }
                if locals.insert(name.clone(), inferred.clone()).is_some() {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3002",
                        format!("duplicate local variable '{name}'"),
                        Some(*span),
                    ));
                }
                scope.declare(name.clone(), *mutable, *span);
                Some(TirStatement::Let(ct_tir::TirLet {
                    name: name.clone(),
                    mutable: *mutable,
                    ty: inferred,
                    value: initializer,
                    span: *span,
                }))
            }
            Statement::Const {
                name,
                ty,
                value,
                span,
            } => {
                let value_tir = self.check_expr(value, scope, locals)?;
                let inferred = ty.as_ref().map_or_else(|| value_tir.ty().clone(), ast_type);
                if locals.insert(name.clone(), inferred.clone()).is_some() {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3002",
                        format!("duplicate constant '{name}'"),
                        Some(*span),
                    ));
                }
                Some(TirStatement::Const {
                    name: name.clone(),
                    ty: inferred,
                    value: value_tir,
                    span: *span,
                })
            }
            Statement::Return { value, span } => {
                let value = value
                    .as_ref()
                    .and_then(|expr| self.check_expr(expr, scope, locals));
                if let Some(value) = &value {
                    if *return_type != Type::Void
                        && value.ty() != return_type
                        && !compatible_assignment(value.ty(), return_type)
                    {
                        self.diagnostics.push(Diagnostic::error(
                            "CT3005",
                            format!(
                                "return value has type {}, expected {}",
                                type_name(value.ty()),
                                type_name(return_type)
                            ),
                            Some(*span),
                        ));
                    }
                } else if *return_type != Type::Void {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3005",
                        format!("missing return value of type {}", type_name(return_type)),
                        Some(*span),
                    ));
                }
                if matches!(return_type, Type::Reference { .. }) {
                    if let Some(value) = &value {
                        if matches!(value, ct_tir::TirExpr::Unary { operator, .. } if operator == "&")
                        {
                            self.diagnostics.push(Diagnostic::error(
                                "CT4010",
                                "borrowed references cannot be returned until lifetime flow lowering exists",
                                Some(*span),
                            ));
                        }
                    }
                }
                Some(TirStatement::Return { value, span: *span })
            }
            Statement::Expression { value, span } => self
                .check_expr(value, scope, locals)
                .map(|value| TirStatement::Expression { value, span: *span }),
            Statement::Block(block) => {
                let mut nested_locals = locals.clone();
                let mut nested_scope = OwnershipScope::default();
                let mut statements = Vec::new();
                for statement in &block.statements {
                    if let Some(statement) = self.check_statement(
                        statement,
                        &mut nested_scope,
                        &mut nested_locals,
                        return_type,
                    ) {
                        statements.push(statement);
                    }
                }
                let tail = block
                    .tail
                    .as_ref()
                    .and_then(|expr| self.check_expr(expr, &mut nested_scope, &nested_locals));
                let ty = tail.as_ref().map_or(Type::Void, |expr| expr.ty().clone());
                Some(TirStatement::Block(TirBlock {
                    statements,
                    tail,
                    ty,
                    span: block.span,
                }))
            }
            Statement::Break(span) => Some(TirStatement::Break(*span)),
            Statement::Continue(span) => Some(TirStatement::Continue(*span)),
            Statement::If {
                condition,
                then_block,
                else_block,
                span,
            } => {
                let condition = self.check_expr(condition, scope, locals)?;
                if condition.ty() != &Type::Bool {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3010",
                        "if condition must have type bool",
                        Some(*span),
                    ));
                }
                let then_tir = self.check_block(then_block, scope, locals, return_type)?;
                let else_tir = else_block
                    .as_ref()
                    .and_then(|block| self.check_block(block, scope, locals, return_type));
                Some(TirStatement::If {
                    condition,
                    then_block: then_tir,
                    else_block: else_tir,
                    span: *span,
                })
            }
            Statement::While {
                condition,
                body,
                span,
            } => {
                let condition = self.check_expr(condition, scope, locals)?;
                if condition.ty() != &Type::Bool {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3010",
                        "while condition must have type bool",
                        Some(*span),
                    ));
                }
                let body = self.check_block(body, scope, locals, return_type)?;
                Some(TirStatement::While {
                    condition,
                    body,
                    span: *span,
                })
            }
            Statement::ForEach {
                variable,
                iterable,
                body,
                span,
            } => {
                let iterable = self.check_expr(iterable, scope, locals)?;
                let element_type = match iterable.ty() {
                    Type::Array(inner, _) | Type::Vector(inner) => (**inner).clone(),
                    _ => {
                        self.diagnostics.push(Diagnostic::error(
                            "CT6024",
                            "for-in iterable must be Array or Vector",
                            Some(*span),
                        ));
                        Type::Error
                    }
                };
                let mut nested_locals = locals.clone();
                nested_locals.insert(variable.clone(), element_type);
                let body = self.check_block(body, scope, &nested_locals, return_type)?;
                Some(TirStatement::ForEach {
                    variable: variable.clone(),
                    iterable,
                    body,
                    span: *span,
                })
            }
            Statement::For {
                initializer,
                condition,
                increment,
                body,
                span,
            } => {
                let initializer = initializer
                    .as_ref()
                    .and_then(|statement| {
                        self.check_statement(statement, scope, locals, return_type)
                    })
                    .map(Box::new);
                let condition = condition
                    .as_ref()
                    .and_then(|expr| self.check_expr(expr, scope, locals));
                if let Some(condition) = &condition {
                    if condition.ty() != &Type::Bool {
                        self.diagnostics.push(Diagnostic::error(
                            "CT3010",
                            "for condition must have type bool",
                            Some(*span),
                        ));
                    }
                }
                let increment = increment
                    .as_ref()
                    .and_then(|statement| {
                        self.check_statement(statement, scope, locals, return_type)
                    })
                    .map(Box::new);
                let body = self.check_block(body, scope, locals, return_type)?;
                Some(TirStatement::For {
                    initializer,
                    condition,
                    increment,
                    body,
                    span: *span,
                })
            }
            Statement::Loop { body, span } => {
                let body = self.check_block(body, scope, locals, return_type)?;
                Some(TirStatement::Loop { body, span: *span })
            }
            Statement::AssignMember {
                object,
                name,
                value,
                span,
            } => {
                let object = self.check_expr(object, scope, locals)?;
                let value = self.check_expr(value, scope, locals)?;
                if let Type::Named(struct_name) = object.ty() {
                    if let Some(field_type) = self
                        .declared_structs
                        .get(struct_name)
                        .and_then(|fields| fields.iter().find(|(field_name, _)| field_name == name))
                        .map(|(_, ty)| ty)
                    {
                        if value.ty() != field_type
                            && !compatible_assignment(value.ty(), field_type)
                        {
                            self.diagnostics.push(Diagnostic::error(
                                "CT5014",
                                format!(
                                    "field '{}' has type {}, expected {}",
                                    name,
                                    type_name(value.ty()),
                                    type_name(field_type)
                                ),
                                Some(*span),
                            ));
                        }
                    } else {
                        self.diagnostics.push(Diagnostic::error(
                            "CT5015",
                            format!("unknown field '{}'", name),
                            Some(*span),
                        ));
                    }
                } else {
                    self.diagnostics.push(Diagnostic::error(
                        "CT5016",
                        "field assignment requires a nominal struct value",
                        Some(*span),
                    ));
                }
                Some(TirStatement::AssignMember {
                    object,
                    name: name.clone(),
                    value,
                    span: *span,
                })
            }
            Statement::CompoundAssign {
                name,
                operator,
                value,
                span,
            } => {
                let binding = scope.binding(name);
                if binding.is_none() {
                    self.diagnostics.push(Diagnostic::error(
                        "CT4001",
                        format!("use of undeclared variable '{name}'"),
                        Some(*span),
                    ));
                } else if matches!(binding.map(|binding| binding.mutable), Some(false)) {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3011",
                        format!("cannot assign to immutable variable '{name}'"),
                        Some(*span),
                    ));
                }
                let value = self.check_expr(value, scope, locals)?;
                let ty = locals.get(name).cloned().unwrap_or(Type::Error);
                if ty.is_numeric() && value.ty().is_numeric() {
                    Some(TirStatement::CompoundAssign {
                        name: name.clone(),
                        operator: operator.clone(),
                        value,
                        span: *span,
                    })
                } else {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3012",
                        "compound assignment requires numeric operands",
                        Some(*span),
                    ));
                    None
                }
            }
            Statement::Assign { name, value, span } => {
                let binding = scope.binding(name);
                if binding.is_none() {
                    self.diagnostics.push(Diagnostic::error(
                        "CT4001",
                        format!("use of undeclared variable '{name}'"),
                        Some(*span),
                    ));
                } else if matches!(binding.map(|binding| binding.mutable), Some(false)) {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3011",
                        format!("cannot assign to immutable variable '{name}'"),
                        Some(*span),
                    ));
                }
                let value = self.check_expr(value, scope, locals)?;
                if let Some(declared) = locals.get(name) {
                    if value.ty() != declared && !compatible_assignment(value.ty(), declared) {
                        self.diagnostics.push(Diagnostic::error(
                            "CT3012",
                            format!(
                                "cannot assign {} to {}",
                                type_name(value.ty()),
                                type_name(declared)
                            ),
                            Some(*span),
                        ));
                    }
                }
                Some(TirStatement::Assign {
                    name: name.clone(),
                    value,
                    span: *span,
                })
            }
        }
    }

    fn check_expr(
        &mut self,
        expr: &Expr,
        scope: &mut OwnershipScope,
        locals: &HashMap<String, Type>,
    ) -> Option<TirExpr> {
        match expr {
            Expr::Name(name, span) => {
                if let Ok(binding) = scope.use_binding(name, *span) {
                    let ty = locals
                        .get(name)
                        .cloned()
                        .unwrap_or(Type::Named(name.clone()));
                    let _ = binding;
                    Some(TirExpr::Name {
                        name: name.clone(),
                        ty,
                        span: *span,
                    })
                } else if let Some(ty) = locals.get(name) {
                    Some(TirExpr::Name {
                        name: name.clone(),
                        ty: ty.clone(),
                        span: *span,
                    })
                } else if let Some(ty) = self.functions.get(name) {
                    Some(TirExpr::Name {
                        name: name.clone(),
                        ty: ty.clone(),
                        span: *span,
                    })
                } else {
                    let diagnostic = Diagnostic::error(
                        "CT3006",
                        format!("cannot find value '{name}' in this scope"),
                        Some(*span),
                    );
                    self.diagnostics.push(diagnostic);
                    Some(TirExpr::Name {
                        name: name.clone(),
                        ty: Type::Error,
                        span: *span,
                    })
                }
            }
            Expr::Integer(value, span) => {
                if value.replace('_', "").parse::<i32>().is_err() {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3007",
                        "integer literal cannot be represented by i32",
                        Some(*span),
                    ));
                }
                Some(TirExpr::Literal {
                    value: ct_tir::TirLiteral::Integer(value.replace('_', "")),
                    ty: Type::I32,
                    span: *span,
                })
            }
            Expr::Float(value, span) => Some(TirExpr::Literal {
                value: ct_tir::TirLiteral::Float(value.clone()),
                ty: Type::F64,
                span: *span,
            }),
            Expr::String(value, span) => Some(TirExpr::Literal {
                value: ct_tir::TirLiteral::String(value.clone()),
                ty: Type::String,
                span: *span,
            }),
            Expr::Boolean(value, span) => Some(TirExpr::Literal {
                value: ct_tir::TirLiteral::Boolean(*value),
                ty: Type::Bool,
                span: *span,
            }),
            Expr::Try { operand, span } => {
                let operand = self.check_expr(operand, scope, locals)?;
                let ty = match operand.ty() {
                    Type::Optional(inner) => (**inner).clone(),
                    Type::Result(ok, _) => (**ok).clone(),
                    _ => {
                        self.diagnostics.push(Diagnostic::error(
                            "CT6010",
                            "postfix ? requires Optional<T> or Result<T, E>",
                            Some(*span),
                        ));
                        Type::Error
                    }
                };
                Some(ct_tir::TirExpr::Try {
                    operand: Box::new(operand),
                    ty,
                    span: *span,
                })
            }
            Expr::Unary {
                operator,
                operand,
                span,
            } => {
                let operand = self.check_expr(operand, scope, locals)?;
                let (text, ty) = match operator {
                    UnaryOperator::Negate => (
                        "-",
                        if operand.ty().is_numeric() {
                            operand.ty().clone()
                        } else {
                            Type::Error
                        },
                    ),
                    UnaryOperator::Not => (
                        "!",
                        if operand.ty() == &Type::Bool {
                            Type::Bool
                        } else {
                            Type::Error
                        },
                    ),
                    UnaryOperator::BitNot => (
                        "~",
                        if operand.ty().is_integer() {
                            operand.ty().clone()
                        } else {
                            Type::Error
                        },
                    ),
                    UnaryOperator::Borrow => {
                        if let TirExpr::Name { name, .. } = &operand {
                            if let Err(diagnostic) = scope.borrow_immutable(name, *span) {
                                self.diagnostics.push(diagnostic);
                            }
                        }
                        (
                            "&",
                            Type::Reference {
                                mutable: false,
                                inner: Box::new(operand.ty().clone()),
                            },
                        )
                    }
                };
                if matches!(ty, Type::Error) {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3008",
                        "invalid unary operator operand",
                        Some(*span),
                    ));
                }
                Some(TirExpr::Unary {
                    operator: text.into(),
                    operand: Box::new(operand),
                    ty,
                    span: *span,
                })
            }
            Expr::Binary {
                left,
                operator,
                right,
                span,
            } => {
                let left = self.check_expr(left, scope, locals)?;
                let right = self.check_expr(right, scope, locals)?;
                let text = format!("{:?}", operator);
                let ty = binary_type(operator, left.ty(), right.ty());
                if matches!(ty, Type::Error) {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3009",
                        "invalid binary operator operands",
                        Some(*span),
                    ));
                }
                Some(TirExpr::Binary {
                    left: Box::new(left),
                    operator: text,
                    right: Box::new(right),
                    ty,
                    span: *span,
                })
            }
            Expr::Call {
                callee,
                arguments,
                span,
            } => {
                let callee = self.check_expr(callee, scope, locals)?;
                let mut checked_arguments = Vec::new();
                for argument in arguments {
                    if let Some(argument) = self.check_expr(argument, scope, locals) {
                        checked_arguments.push(argument);
                    }
                }
                if let TirExpr::Member { object, name, .. } = &callee {
                    if matches!(object.ty(), Type::Vector(_)) {
                        match name.as_str() {
                            "push" => {
                                if checked_arguments.len() != 1 {
                                    self.diagnostics.push(Diagnostic::error(
                                        "CT6020",
                                        "Vector.push expects exactly one argument",
                                        Some(*span),
                                    ));
                                }
                                return Some(TirExpr::Call {
                                    callee: Box::new(callee),
                                    arguments: checked_arguments,
                                    ty: Type::Void,
                                    span: *span,
                                });
                            }
                            "len" => {
                                if !checked_arguments.is_empty() {
                                    self.diagnostics.push(Diagnostic::error(
                                        "CT6021",
                                        "Vector.len expects no arguments",
                                        Some(*span),
                                    ));
                                }
                                return Some(TirExpr::Call {
                                    callee: Box::new(callee),
                                    arguments: checked_arguments,
                                    ty: Type::I32,
                                    span: *span,
                                });
                            }
                            "get" => {
                                if checked_arguments.len() != 1 {
                                    self.diagnostics.push(Diagnostic::error(
                                        "CT6022",
                                        "Vector.get expects exactly one index argument",
                                        Some(*span),
                                    ));
                                }
                                let inner = match object.ty() {
                                    Type::Vector(inner) => (**inner).clone(),
                                    _ => Type::Error,
                                };
                                return Some(TirExpr::Call {
                                    callee: Box::new(callee),
                                    arguments: checked_arguments,
                                    ty: Type::Optional(Box::new(inner)),
                                    span: *span,
                                });
                            }
                            _ => self.diagnostics.push(Diagnostic::error(
                                "CT6023",
                                format!("unknown Vector method '{}'", name),
                                Some(*span),
                            )),
                        }
                    }
                }
                if let TirExpr::Name { name, .. } = &callee {
                    if let Some(function_type) = self.functions.get(name).cloned() {
                        return Some(TirExpr::Call {
                            callee: Box::new(callee),
                            arguments: checked_arguments,
                            ty: function_type,
                            span: *span,
                        });
                    }
                }
                Some(TirExpr::Call {
                    callee: Box::new(callee),
                    arguments: checked_arguments,
                    ty: Type::Void,
                    span: *span,
                })
            }
            Expr::StructLiteral { name, fields, span } => {
                let declared_fields = self.declared_structs.get(name).cloned();
                if declared_fields.is_none() {
                    self.diagnostics.push(Diagnostic::error(
                        "CT5013",
                        format!("unknown struct '{}'", name),
                        Some(*span),
                    ));
                }
                let mut checked_fields = Vec::new();
                for (field_name, field_expr) in fields {
                    if let Some(field_type) = declared_fields.as_ref().and_then(|fields| {
                        fields
                            .iter()
                            .find(|(candidate, _)| candidate == field_name)
                            .map(|(_, ty)| ty)
                    }) {
                        let checked = self.check_expr(field_expr, scope, locals)?;
                        if checked.ty() != field_type
                            && !compatible_assignment(checked.ty(), field_type)
                        {
                            self.diagnostics.push(Diagnostic::error(
                                "CT5014",
                                format!(
                                    "field '{}' has type {}, expected {}",
                                    field_name,
                                    type_name(checked.ty()),
                                    type_name(field_type)
                                ),
                                Some(*span),
                            ));
                        }
                        checked_fields.push((field_name.clone(), checked));
                    } else if declared_fields.is_some() {
                        self.diagnostics.push(Diagnostic::error(
                            "CT5015",
                            format!("unknown field '{}' in struct '{}'", field_name, name),
                            Some(*span),
                        ));
                        let checked = self.check_expr(field_expr, scope, locals)?;
                        checked_fields.push((field_name.clone(), checked));
                    } else {
                        let checked = self.check_expr(field_expr, scope, locals)?;
                        checked_fields.push((field_name.clone(), checked));
                    }
                }
                Some(TirExpr::StructLiteral {
                    name: name.clone(),
                    fields: checked_fields,
                    ty: Type::Named(name.clone()),
                    span: *span,
                })
            }
            Expr::Match {
                scrutinee,
                arms,
                span,
            } => {
                let scrutinee = self.check_expr(scrutinee, scope, locals)?;
                let mut checked_arms = Vec::new();
                let mut result_type = Type::Void;
                for (index, arm) in arms.iter().enumerate() {
                    if arm.guard.is_some() {
                        self.diagnostics.push(Diagnostic::error(
                            "CT6007",
                            "guarded match arms are not implemented yet",
                            Some(arm.span),
                        ));
                    }
                    let pattern = match &arm.pattern {
                        MatchPattern::Wildcard => ct_tir::TirMatchPattern::Wildcard,
                        MatchPattern::Binding(name) => {
                            self.diagnostics.push(Diagnostic::error(
                                "CT6007",
                                "binding match patterns require scoped lowering and are not implemented yet",
                                Some(arm.span),
                            ));
                            ct_tir::TirMatchPattern::Binding(name.clone())
                        }
                        MatchPattern::EnumVariant {
                            enum_name,
                            variant,
                            bindings,
                        } => ct_tir::TirMatchPattern::EnumVariant {
                            enum_name: enum_name.clone(),
                            variant: variant.clone(),
                            bindings: bindings.clone(),
                        },
                        MatchPattern::Literal(literal) => {
                            let checked = self.check_expr(literal, scope, locals)?;
                            match checked {
                                ct_tir::TirExpr::Literal { value, .. } => {
                                    ct_tir::TirMatchPattern::Literal(value)
                                }
                                _ => {
                                    self.diagnostics.push(Diagnostic::error(
                                        "CT6007",
                                        "match literal pattern must be a literal",
                                        Some(arm.span),
                                    ));
                                    ct_tir::TirMatchPattern::Wildcard
                                }
                            }
                        }
                    };
                    let guard = arm
                        .guard
                        .as_ref()
                        .and_then(|g| self.check_expr(g, scope, locals));
                    let body = self.check_expr(&arm.body, scope, locals)?;
                    if index == 0 {
                        result_type = body.ty().clone();
                    } else if body.ty() != &result_type {
                        self.diagnostics.push(Diagnostic::error(
                            "CT3009",
                            "match arms must have compatible result types",
                            Some(arm.span),
                        ));
                    }
                    checked_arms.push(ct_tir::TirMatchArm {
                        pattern,
                        guard,
                        body,
                        span: arm.span,
                    });
                }
                if !arms
                    .iter()
                    .any(|arm| matches!(arm.pattern, MatchPattern::Wildcard))
                {
                    self.diagnostics.push(Diagnostic::error(
                        "CT6007",
                        "match expression requires a wildcard arm",
                        Some(*span),
                    ));
                }
                Some(ct_tir::TirExpr::Match {
                    scrutinee: Box::new(scrutinee),
                    arms: checked_arms,
                    ty: result_type,
                    span: *span,
                })
            }
            Expr::ArrayLiteral { elements, span } => {
                let mut checked = Vec::new();
                let mut element_type = Type::Error;
                for (index, element) in elements.iter().enumerate() {
                    if let Some(value) = self.check_expr(element, scope, locals) {
                        if index == 0 {
                            element_type = value.ty().clone();
                        } else if value.ty() != &element_type {
                            self.diagnostics.push(Diagnostic::error(
                                "CT3019",
                                "array literal elements must have the same type",
                                Some(*span),
                            ));
                        }
                        checked.push(value);
                    }
                }
                if element_type == Type::Error && checked.is_empty() {
                    element_type = Type::Void;
                }
                let length = u64::try_from(checked.len()).unwrap_or(u64::MAX);
                Some(ct_tir::TirExpr::ArrayLiteral {
                    elements: checked,
                    ty: Type::Array(Box::new(element_type), Some(length)),
                    span: *span,
                })
            }
            Expr::Index {
                object,
                index,
                span,
            } => {
                let object = self.check_expr(object, scope, locals)?;
                let index = self.check_expr(index, scope, locals)?;
                let element_type = match object.ty() {
                    Type::Array(inner, _) => (**inner).clone(),
                    Type::Vector(inner) => (**inner).clone(),
                    _ => {
                        self.diagnostics.push(Diagnostic::error(
                            "CT3017",
                            "indexing requires an array type",
                            Some(*span),
                        ));
                        Type::Error
                    }
                };
                if !index.ty().is_integer() {
                    self.diagnostics.push(Diagnostic::error(
                        "CT3018",
                        "array index must be an integer",
                        Some(*span),
                    ));
                }
                Some(TirExpr::Index {
                    object: Box::new(object),
                    index: Box::new(index),
                    ty: element_type,
                    span: *span,
                })
            }
            Expr::Member { object, name, span } => {
                let object = self.check_expr(object, scope, locals)?;
                let field_type = match object.ty() {
                    Type::Named(struct_name) => self
                        .declared_structs
                        .get(struct_name)
                        .and_then(|fields| fields.iter().find(|(field_name, _)| field_name == name))
                        .map(|(_, ty)| ty.clone()),
                    _ => None,
                };
                if let Some(field_type) = field_type {
                    Some(TirExpr::Member {
                        object: Box::new(object),
                        name: name.clone(),
                        ty: field_type,
                        span: *span,
                    })
                } else {
                    self.diagnostics.push(Diagnostic::error(
                        "CT5015",
                        format!("unknown field '{}'", name),
                        Some(*span),
                    ));
                    Some(TirExpr::Member {
                        object: Box::new(object),
                        name: name.clone(),
                        ty: Type::Error,
                        span: *span,
                    })
                }
            }
        }
    }

    fn check_block(
        &mut self,
        block: &ct_parser::Block,
        scope: &OwnershipScope,
        locals: &HashMap<String, Type>,
        return_type: &Type,
    ) -> Option<TirBlock> {
        let mut nested_locals = locals.clone();
        let mut nested_scope = scope.inherit();
        let mut statements = Vec::new();
        for statement in &block.statements {
            if let Some(statement) = self.check_statement(
                statement,
                &mut nested_scope,
                &mut nested_locals,
                return_type,
            ) {
                statements.push(statement);
            }
        }
        let tail = block
            .tail
            .as_ref()
            .and_then(|expr| self.check_expr(expr, &mut nested_scope, &nested_locals));
        let ty = tail.as_ref().map_or(Type::Void, |expr| expr.ty().clone());
        Some(TirBlock {
            statements,
            tail,
            ty,
            span: block.span,
        })
    }
}

fn ast_type(ty: &AstType) -> Type {
    match ty {
        AstType::Named { path, arguments } => {
            if arguments.is_empty() {
                let name = path.last().map_or("", String::as_str);
                match name {
                    "Sendable" => Type::Sendable,
                    "Syncable" => Type::Syncable,
                    _ => Type::from_name(name),
                }
            } else {
                let name = path.last().map_or("", String::as_str);
                if name == "Optional" && !arguments.is_empty() {
                    Type::Optional(Box::new(ast_type(&arguments[0])))
                } else if name == "Result" && arguments.len() >= 2 {
                    Type::Result(
                        Box::new(ast_type(&arguments[0])),
                        Box::new(ast_type(&arguments[1])),
                    )
                } else if name == "Vector" && !arguments.is_empty() {
                    Type::Vector(Box::new(ast_type(&arguments[0])))
                } else if name == "Array" && !arguments.is_empty() {
                    let element = ast_type(&arguments[0]);
                    let length = arguments.get(1).and_then(|ty| match ty {
                        AstType::Named { path, arguments } if arguments.is_empty() => {
                            path.last().and_then(|literal| literal.parse::<u64>().ok())
                        }
                        _ => None,
                    });
                    Type::Array(Box::new(element), length)
                } else {
                    Type::Named(format!("{}<{}>", name, arguments.len()))
                }
            }
        }
        AstType::Reference { mutable, inner } => Type::Reference {
            mutable: *mutable,
            inner: Box::new(ast_type(inner)),
        },
    }
}

fn binary_type(operator: &BinaryOperator, left: &Type, right: &Type) -> Type {
    use BinaryOperator::*;
    match operator {
        LogicalAnd | LogicalOr => {
            if left == &Type::Bool && right == &Type::Bool {
                Type::Bool
            } else {
                Type::Error
            }
        }
        Equal | NotEqual => {
            if left != &Type::Error
                && right != &Type::Error
                && (left == right || left.is_numeric() && right.is_numeric())
            {
                Type::Bool
            } else {
                Type::Error
            }
        }
        Less | LessEqual | Greater | GreaterEqual => {
            if left.is_numeric() && right.is_numeric() {
                Type::Bool
            } else {
                Type::Error
            }
        }
        Coalesce => {
            if left == right {
                left.clone()
            } else {
                Type::Error
            }
        }
        _ => {
            if left.is_numeric() && right.is_numeric() {
                if matches!(operator, Divide | Remainder) || left == right {
                    left.clone()
                } else {
                    numeric_common(left, right)
                }
            } else if matches!(operator, BitAnd | BitOr | BitXor | ShiftLeft | ShiftRight)
                && left.is_integer()
                && right.is_integer()
            {
                left.clone()
            } else {
                Type::Error
            }
        }
    }
}

fn numeric_common(left: &Type, right: &Type) -> Type {
    if matches!(left, Type::F64 | Type::F32) || matches!(right, Type::F64 | Type::F32) {
        Type::F64
    } else {
        left.clone()
    }
}

fn compatible_assignment(source: &Type, target: &Type) -> bool {
    match (source, target) {
        (Type::Array(source_inner, _), Type::Array(target_inner, _))
        | (Type::Array(source_inner, _), Type::Vector(target_inner))
        | (Type::Vector(source_inner), Type::Vector(target_inner)) => source_inner == target_inner,
        _ => {
            source == target
                || source == &Type::I32 && target.is_numeric()
                || source == &Type::F64 && target == &Type::F32
        }
    }
}

fn type_name(ty: &Type) -> String {
    format!("{ty:?}").to_lowercase()
}

fn has_explicit_return(statements: &[Statement]) -> bool {
    statements
        .iter()
        .any(|statement| matches!(statement, Statement::Return { .. }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ct_parser::parse;
    use ct_source::FileId;

    #[test]
    fn infers_local_and_returns_typed_tir() {
        let parsed = parse(
            FileId(0),
            "fn main() -> i32 {\n let answer: i32 = 40 + 2\n return answer\n}",
        );
        assert!(parsed.diagnostics.is_empty());
        let checked = check(&parsed.program);
        assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
        assert_eq!(checked.tir.functions.len(), 1);
        assert!(ct_tir::verify(&checked.tir));
    }

    #[test]
    fn reports_unknown_names() {
        let parsed = parse(FileId(0), "fn main() -> i32 { missing }");
        let checked = check(&parsed.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT3006")
        );
    }

    #[test]
    fn validates_v03_trait_implementations() {
        let valid = parse(
            FileId(0),
            "trait Numeric {}
impl Numeric for i32 { }",
        );
        let checked = check(&valid.program);
        assert!(
            !checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5006" || diagnostic.code == "CT5007")
        );

        let unknown = parse(FileId(0), "impl Missing for i32 { }");
        let checked = check(&unknown.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5006")
        );

        let duplicate = parse(
            FileId(0),
            "trait Numeric {}
impl Numeric for i32 { }
impl Numeric for i32 { }",
        );
        let checked = check(&duplicate.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5007")
        );
    }

    #[test]
    fn tracks_async_metadata_as_unsupported() {
        let async_source = parse(FileId(0), "async fn worker() {}");
        let checked = check(&async_source.program);
        assert!(
            async_source.diagnostics.iter().any(|d| d.code == "CT6001")
                || checked.diagnostics.iter().any(|d| d.code == "CT6030")
        );
    }

    #[test]
    fn rejects_send_sync_and_async_without_lowering() {
        let async_source = parse(FileId(0), "async fn worker() {}");
        let checked = check(&async_source.program);
        assert!(
            async_source.diagnostics.iter().any(|d| d.code == "CT6001")
                || checked.diagnostics.iter().any(|d| d.code == "CT6030")
        );

        let send_source = parse(FileId(0), "fn worker(Sendable value) {}");
        let checked = check(&send_source.program);
        assert!(checked.diagnostics.iter().any(|d| d.code == "CT6031"));
    }

    #[test]
    fn validates_vector_type_lowering() {
        let valid = parse(
            FileId(0),
            "fn main() { let values: Vector<i32> = [1, 2, 3] }",
        );
        let checked = check(&valid.program);
        assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    }

    #[test]
    fn validates_homogeneous_array_literals() {
        let valid = parse(FileId(0), "fn main() { let values = [1, 2, 3] }");
        let checked = check(&valid.program);
        assert!(!checked.diagnostics.iter().any(|d| d.code == "CT3019"));

        let mixed = parse(FileId(0), "fn main() { let values = [1, true, 3] }");
        let checked = check(&mixed.program);
        assert!(checked.diagnostics.iter().any(|d| d.code == "CT3019"));
    }

    #[test]
    fn reports_duplicate_enum_variants() {
        let parsed = parse(FileId(0), "enum State { Idle, Idle, Dead }");
        let checked = check(&parsed.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5018")
        );
    }

    #[test]
    fn validates_optional_and_result_try_types() {
        let optional = parse(
            FileId(0),
            "fn maybe() -> Optional<i32> { 1 }
fn main() { let value = maybe()? }",
        );
        let checked = check(&optional.program);
        assert!(
            !checked.diagnostics.iter().any(|d| d.code == "CT6010"),
            "{:?}",
            checked.diagnostics
        );

        let invalid = parse(FileId(0), "fn main() { let value = 42? }");
        let checked = check(&invalid.program);
        assert!(checked.diagnostics.iter().any(|d| d.code == "CT6010"));
    }

    #[test]
    fn validates_payload_enum_match_patterns() {
        let parsed = parse(
            FileId(0),
            "enum NetworkState { Disconnected, Connecting(String) }
fn main(NetworkState state) { match state { NetworkState.Connecting(address) => 1, _ => 0 } }",
        );
        let checked = check(&parsed.program);
        assert!(
            !checked.diagnostics.iter().any(|d| d.code == "CT6007"),
            "{:?}",
            checked.diagnostics
        );
    }

    #[test]
    fn validates_nominal_struct_literals() {
        let valid = parse(
            FileId(0),
            "struct Vector2 { i32 x i32 y }
fn main() { let p = Vector2 { x: 10, y: 20 } }",
        );
        let checked = check(&valid.program);
        assert!(
            !checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5013"
                    || diagnostic.code == "CT5014"
                    || diagnostic.code == "CT5015")
        );

        let unknown_field = parse(
            FileId(0),
            "struct Vector2 { i32 x i32 y }
fn main() { let p = Vector2 { x: 10, z: 20 } }",
        );
        let checked = check(&unknown_field.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5015")
        );
    }

    #[test]
    fn reports_duplicate_nominal_struct_fields() {
        let parsed = parse(FileId(0), "struct Vector2 { i32 x i32 x }");
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let checked = check(&parsed.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5012")
        );
    }

    #[test]
    fn reports_duplicate_functions() {
        let parsed = parse(FileId(0), "fn main() {} fn main() {}");
        let checked = check(&parsed.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT3001")
        );
    }

    #[test]
    fn validates_associated_type_bindings() {
        let unknown = parse(
            FileId(0),
            "trait Container { type Item }
impl Container for i32 { type Other = i64 }",
        );
        let checked = check(&unknown.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5008")
        );

        let duplicate = parse(
            FileId(0),
            "trait Container { type Item }
impl Container for i32 { type Item = i64 type Item = i32 }",
        );
        let checked = check(&duplicate.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5009")
        );
    }

    #[test]
    fn validates_associated_type_resolution() {
        let valid = parse(
            FileId(0),
            "trait Container { type Item }
impl Container for i32 { type Item = i64 }",
        );
        let checked = check(&valid.program);
        assert!(
            !checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5008" || diagnostic.code == "CT5010")
        );

        let ambiguous = parse(
            FileId(0),
            "trait Container { type Item }
impl Container for i32 { type Item = i64 type Item = i64 }",
        );
        let checked = check(&ambiguous.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5009")
        );
    }

    #[test]
    fn reports_control_flow_assignment_to_immutable_binding() {
        let parsed = parse(
            ct_source::FileId(0),
            "fn main() -> i32 {\n let x: i32 = 56\n if x == 56 {\n x = 57\n }\n}",
        );
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let checked = check(&parsed.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT3011")
        );
    }

    #[test]
    fn validates_v03_generic_constraints() {
        let valid = parse(
            FileId(0),
            "trait Numeric {}\nfn add<T>(T a, T b) -> T where T: Numeric { return a }",
        );
        let checked = check(&valid.program);
        assert!(
            !checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5003" || diagnostic.code == "CT5004")
        );

        let unknown = parse(
            FileId(0),
            "fn add<T>(T a, T b) -> T where T: Unknown { return a }",
        );
        let checked = check(&unknown.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5004")
        );

        let undeclared = parse(
            FileId(0),
            "fn add(T a, T b) -> T where U: Numeric { return a }",
        );
        let checked = check(&undeclared.program);
        assert!(
            checked
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT5003")
        );
    }
}
