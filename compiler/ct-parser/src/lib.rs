use ct_diagnostics::Diagnostic;
use ct_lexer::{Lexed, Token, TokenKind, lex};
use ct_source::{FileId, Span};

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub module: Option<Vec<String>>,
    pub imports: Vec<Import>,
    pub functions: Vec<Function>,
    pub traits: Vec<TraitDeclaration>,
    pub interfaces: Vec<InterfaceDeclaration>,
    pub impls: Vec<ImplDeclaration>,
    pub structs: Vec<StructDeclaration>,
    pub enums: Vec<EnumDeclaration>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Import {
    pub path: Vec<String>,
    pub wildcard: bool,
    pub alias: Option<String>,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: String,
    pub type_parameters: Vec<String>,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<Type>,
    pub constraints: Vec<String>,
    pub body: Block,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub ty: Type,
    pub name: String,
    pub default: Option<Expr>,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Named {
        path: Vec<String>,
        arguments: Vec<Type>,
    },
    Reference {
        mutable: bool,
        inner: Box<Type>,
    },
}
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub statements: Vec<Statement>,
    pub tail: Option<Expr>,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Let {
        mutable: bool,
        name: String,
        ty: Option<Type>,
        value: Expr,
        span: Span,
    },
    Const {
        name: String,
        ty: Option<Type>,
        value: Expr,
        span: Span,
    },
    Return {
        value: Option<Expr>,
        span: Span,
    },
    Expression {
        value: Expr,
        span: Span,
    },
    If {
        condition: Expr,
        then_block: Block,
        else_block: Option<Block>,
        span: Span,
    },
    While {
        condition: Expr,
        body: Block,
        span: Span,
    },
    Loop {
        body: Block,
        span: Span,
    },
    ForEach {
        variable: String,
        iterable: Expr,
        body: Block,
        span: Span,
    },
    For {
        initializer: Option<Box<Statement>>,
        condition: Option<Expr>,
        increment: Option<Box<Statement>>,
        body: Block,
        span: Span,
    },
    Assign {
        name: String,
        value: Expr,
        span: Span,
    },
    CompoundAssign {
        name: String,
        operator: String,
        value: Expr,
        span: Span,
    },
    AssignMember {
        object: Expr,
        name: String,
        value: Expr,
        span: Span,
    },
    Block(Block),
    Break(Span),
    Continue(Span),
}
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Name(String, Span),
    Integer(String, Span),
    Float(String, Span),
    String(String, Span),
    Boolean(bool, Span),
    Unary {
        operator: UnaryOperator,
        operand: Box<Expr>,
        span: Span,
    },
    Binary {
        left: Box<Expr>,
        operator: BinaryOperator,
        right: Box<Expr>,
        span: Span,
    },
    Call {
        callee: Box<Expr>,
        arguments: Vec<Expr>,
        span: Span,
    },
    Member {
        object: Box<Expr>,
        name: String,
        span: Span,
    },
    StructLiteral {
        name: String,
        fields: Vec<(String, Expr)>,
        span: Span,
    },
    Try {
        operand: Box<Expr>,
        span: Span,
    },
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<MatchArm>,
        span: Span,
    },
    ArrayLiteral {
        elements: Vec<Expr>,
        span: Span,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },
}
#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pattern: MatchPattern,
    pub guard: Option<Expr>,
    pub body: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MatchPattern {
    Wildcard,
    Binding(String),
    Literal(Expr),
    EnumVariant {
        enum_name: Option<String>,
        variant: String,
        bindings: Vec<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Negate,
    Not,
    BitNot,
    Borrow,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    LogicalAnd,
    LogicalOr,
    BitAnd,
    BitOr,
    BitXor,
    ShiftLeft,
    ShiftRight,
    Coalesce,
}
impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Self::Name(_, s)
            | Self::Integer(_, s)
            | Self::Float(_, s)
            | Self::String(_, s)
            | Self::Boolean(_, s) => *s,
            Self::Unary { span, .. }
            | Self::Binary { span, .. }
            | Self::Call { span, .. }
            | Self::Member { span, .. }
            | Self::StructLiteral { span, .. }
            | Self::Index { span, .. }
            | Self::ArrayLiteral { span, .. }
            | Self::Try { span, .. }
            | Self::Match { span, .. } => *span,
        }
    }
}

#[derive(Debug)]
pub struct ParseOutput {
    pub program: Program,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn parse(file: FileId, source: &str) -> ParseOutput {
    let lexed = lex(file, source);
    parse_tokens(file, lexed)
}
pub fn parse_tokens(file: FileId, lexed: Lexed) -> ParseOutput {
    let mut parser = Parser {
        file,
        tokens: lexed.tokens,
        cursor: 0,
        diagnostics: lexed.diagnostics,
    };
    let program = parser.program();
    ParseOutput {
        program,
        diagnostics: parser.diagnostics,
    }
}

struct Parser {
    file: FileId,
    tokens: Vec<Token>,
    cursor: usize,
    diagnostics: Vec<Diagnostic>,
}

impl Parser {
    fn program(&mut self) -> Program {
        let mut module = None;
        let mut imports = Vec::new();
        let mut functions = Vec::new();
        let mut traits = Vec::new();
        let mut interfaces = Vec::new();
        let mut impls = Vec::new();
        let mut structs = Vec::new();
        let mut enums = Vec::new();
        self.skip_separators();
        while !self.at(&TokenKind::Eof) {
            if self.at(&TokenKind::Module) {
                if module.is_some() {
                    self.error_here("CT2001", "a source file can declare only one module");
                    self.synchronize_top_level();
                    continue;
                }
                module = self.module_declaration();
            } else if self.at(&TokenKind::Import) {
                if let Some(item) = self.import_declaration() {
                    imports.push(item);
                }
            } else if self.at(&TokenKind::Async) {
                self.advance();
                if self.at(&TokenKind::Fn) {
                    self.error_here("CT6001", "async functions are reserved; state-machine lowering is not implemented yet");
                    self.synchronize_top_level();
                } else {
                    self.error_here("CT6002", "expected fn after async");
                    self.synchronize_top_level();
                }
            } else if self.at(&TokenKind::Comptime) {
                self.error_here(
                    "CT6004",
                    "comptime execution is reserved; compile-time engine is not implemented yet",
                );
                self.advance();
                self.synchronize_top_level();
            } else if self.at(&TokenKind::Macro) {
                self.error_here(
                    "CT6005",
                    "macro definitions are reserved; macro expansion is not implemented yet",
                );
                self.advance();
                self.synchronize_top_level();
            } else if self.at(&TokenKind::Reflect) {
                self.error_here(
                    "CT6006",
                    "reflection constructs are reserved; reflection is not implemented yet",
                );
                self.advance();
                self.synchronize_top_level();
            } else if self.at(&TokenKind::Fn) {
                if let Some(item) = self.function() {
                    functions.push(item);
                }
            } else if self.at(&TokenKind::Trait) {
                if let Some(item) = self.trait_declaration() {
                    traits.push(item);
                }
            } else if self.at(&TokenKind::Interface) {
                if let Some(item) = self.interface_declaration() {
                    interfaces.push(item);
                }
            } else if self.at(&TokenKind::Impl) {
                if let Some(item) = self.impl_declaration() {
                    impls.push(item);
                }
            } else if self.at(&TokenKind::Enum) {
                if let Some(item) = self.enum_declaration() {
                    enums.push(item);
                }
            } else if self.at(&TokenKind::Struct) {
                if let Some(item) = self.struct_declaration() {
                    structs.push(item);
                }
            } else {
                self.error_here(
                    "CT2000",
                    "expected a module, import, function, trait, or interface declaration",
                );
                self.synchronize_top_level();
            }
            self.skip_separators();
        }
        Program {
            module,
            imports,
            functions,
            traits,
            interfaces,
            impls,
            structs,
            enums,
        }
    }

    fn module_declaration(&mut self) -> Option<Vec<String>> {
        self.advance();
        let path = self.path()?;
        self.finish_declaration();
        Some(path)
    }
    fn import_declaration(&mut self) -> Option<Import> {
        let start = self.advance().span.start;
        let path = self.path()?;
        let wildcard = if self.at(&TokenKind::Dot) && self.peek_kind(1) == &TokenKind::Star {
            self.advance();
            self.advance();
            true
        } else {
            false
        };
        let alias = if self.eat(&TokenKind::As).is_some() {
            self.identifier("expected an import alias")
        } else {
            None
        };
        let end = self.previous_span().end;
        self.finish_declaration();
        Some(Import {
            path,
            wildcard,
            alias,
            span: Span::new(self.file, start, end),
        })
    }
    fn function(&mut self) -> Option<Function> {
        let start = self.advance().span.start;
        let name = self.identifier("expected a function name")?;
        let mut type_parameters = Vec::new();
        if self.eat(&TokenKind::Less).is_some() {
            loop {
                type_parameters.push(self.identifier("expected a type parameter name")?);
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            self.expect(
                &TokenKind::Greater,
                "expected closing angle bracket after type parameters",
            )?;
        }
        self.expect(
            &TokenKind::LeftParen,
            "expected opening parenthesis after function name",
        )?;
        let mut parameters = Vec::new();
        self.skip_newlines();
        while !self.at(&TokenKind::RightParen) && !self.at(&TokenKind::Eof) {
            let param_start = self.current_span().start;
            let ty = self.ty()?;
            let param_name = self.identifier("expected a parameter name")?;
            let default = if self.eat(&TokenKind::Equal).is_some() {
                Some(self.expression(0)?)
            } else {
                None
            };
            let end = self.previous_span().end;
            parameters.push(Parameter {
                ty,
                name: param_name,
                default,
                span: Span::new(self.file, param_start, end),
            });
            self.skip_newlines();
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
            self.skip_newlines();
        }
        self.expect(
            &TokenKind::RightParen,
            "expected closing parenthesis after parameters",
        )?;
        self.skip_newlines();
        let return_type = if self.eat(&TokenKind::Arrow).is_some() {
            Some(self.ty()?)
        } else {
            None
        };
        self.skip_newlines();
        let mut constraints = Vec::new();
        if self.eat(&TokenKind::Where).is_some() {
            loop {
                let generic = self.identifier("expected a generic parameter after where")?;
                self.expect(
                    &TokenKind::Colon,
                    "expected colon after constrained generic parameter",
                )?;
                let constraint = self.identifier("expected a generic constraint")?;
                constraints.push(format!("{generic}: {constraint}"));
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
        }
        self.skip_newlines();
        let body = self.block()?;
        let span = Span::new(self.file, start, body.span.end);
        Some(Function {
            name,
            type_parameters,
            parameters,
            return_type,
            constraints,
            body,
            span,
        })
    }
    fn trait_declaration(&mut self) -> Option<TraitDeclaration> {
        let start = self.advance().span.start;
        let name = self.identifier("expected a trait name")?;
        self.skip_newlines();
        let mut associated_types = Vec::new();
        if self.at(&TokenKind::LeftBrace) {
            self.advance();
            self.skip_separators();
            while !self.at(&TokenKind::RightBrace) && !self.at(&TokenKind::Eof) {
                if self.at(&TokenKind::Type) {
                    self.advance();
                    if let Some(associated) = self.identifier("expected associated type name") {
                        associated_types.push(associated);
                    }
                } else {
                    self.advance();
                }
                self.skip_separators();
            }
            if self.at(&TokenKind::RightBrace) {
                self.advance();
            }
        }
        let end = self.previous_span().end;
        self.finish_declaration();
        Some(TraitDeclaration {
            name,
            associated_types,
            span: Span::new(self.file, start, end),
        })
    }
    fn interface_declaration(&mut self) -> Option<InterfaceDeclaration> {
        let start = self.advance().span.start;
        let name = self.identifier("expected an interface name")?;
        self.skip_newlines();
        if self.at(&TokenKind::LeftBrace) {
            let _ = self.block();
        }
        let end = self.previous_span().end;
        self.finish_declaration();
        Some(InterfaceDeclaration {
            name,
            span: Span::new(self.file, start, end),
        })
    }
    fn impl_declaration(&mut self) -> Option<ImplDeclaration> {
        let start = self.advance().span.start;
        let trait_name = self.identifier("expected a trait name after impl")?;
        self.expect(&TokenKind::For, "expected 'for' in trait implementation")?;
        let target = self.ty()?;
        self.skip_newlines();
        let mut associated_bindings = Vec::new();
        if self.at(&TokenKind::LeftBrace) {
            self.advance();
            self.skip_separators();
            while !self.at(&TokenKind::RightBrace) && !self.at(&TokenKind::Eof) {
                if self.at(&TokenKind::Type) {
                    self.advance();
                    if let Some(name) = self.identifier("expected associated type name") {
                        self.expect(
                            &TokenKind::Equal,
                            "expected equals sign in associated type binding",
                        )?;
                        associated_bindings.push((name, self.ty()?));
                    }
                } else {
                    self.advance();
                }
                self.skip_separators();
            }
            if self.at(&TokenKind::RightBrace) {
                self.advance();
            }
        }
        let end = self.previous_span().end;
        self.finish_declaration();
        Some(ImplDeclaration {
            trait_name,
            target,
            associated_bindings,
            span: Span::new(self.file, start, end),
        })
    }
    fn enum_declaration(&mut self) -> Option<EnumDeclaration> {
        let start = self.advance().span.start;
        let name = self.identifier("expected an enum name")?;
        self.skip_newlines();
        self.expect(&TokenKind::LeftBrace, "expected opening brace for enum")?;
        let mut variants = Vec::new();
        self.skip_separators();
        while !self.at(&TokenKind::RightBrace) && !self.at(&TokenKind::Eof) {
            let variant_start = self.current_span().start;
            let variant_name = self.identifier("expected enum variant name")?;
            let mut payload = Vec::new();
            if self.eat(&TokenKind::LeftParen).is_some() {
                while !self.at(&TokenKind::RightParen) && !self.at(&TokenKind::Eof) {
                    payload.push(self.ty()?);
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    self.skip_separators();
                }
                self.expect(
                    &TokenKind::RightParen,
                    "expected closing parenthesis after enum variant payload",
                )?;
            }
            let variant_end = self.previous_span().end;
            variants.push(EnumVariant {
                name: variant_name,
                payload,
                span: Span::new(self.file, variant_start, variant_end),
            });
            let _ = self.eat(&TokenKind::Comma);
            self.skip_separators();
        }
        let close = self.expect(&TokenKind::RightBrace, "expected closing brace for enum")?;
        Some(EnumDeclaration {
            name,
            variants,
            span: Span::new(self.file, start, close.span.end),
        })
    }
    fn struct_declaration(&mut self) -> Option<StructDeclaration> {
        let start = self.advance().span.start;
        let name = self.identifier("expected a struct name")?;
        self.skip_newlines();
        self.expect(&TokenKind::LeftBrace, "expected opening brace for struct")?;
        let mut fields = Vec::new();
        self.skip_separators();
        while !self.at(&TokenKind::RightBrace) && !self.at(&TokenKind::Eof) {
            let field_start = self.current_span().start;
            let ty = self.ty()?;
            let field_name = self.identifier("expected a struct field name")?;
            fields.push(StructField {
                name: field_name,
                ty,
                span: Span::new(self.file, field_start, self.previous_span().end),
            });
            self.skip_separators();
        }
        let close = self.expect(&TokenKind::RightBrace, "expected closing brace for struct")?;
        let end = close.span.end;
        self.finish_declaration();
        Some(StructDeclaration {
            name,
            fields,
            span: Span::new(self.file, start, end),
        })
    }
    fn ty(&mut self) -> Option<Type> {
        if let TokenKind::Integer(value) = self.current().kind.clone() {
            self.advance();
            return Some(Type::Named {
                path: vec![value],
                arguments: Vec::new(),
            });
        }
        if self.eat(&TokenKind::Ampersand).is_some() {
            let mutable = self.eat(&TokenKind::Mut).is_some();
            let inner = self.ty()?;
            return Some(Type::Reference {
                mutable,
                inner: Box::new(inner),
            });
        }
        let path = self.path()?;
        let mut arguments = Vec::new();
        if self.at(&TokenKind::Less) {
            self.advance();
            loop {
                arguments.push(self.ty()?);
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            self.expect(
                &TokenKind::Greater,
                "expected closing angle bracket after type arguments",
            )?;
        }
        Some(Type::Named { path, arguments })
    }
    fn path(&mut self) -> Option<Vec<String>> {
        let mut path = vec![self.identifier("expected a name")?];
        loop {
            if self.at(&TokenKind::Dot) && self.peek_kind(1) == &TokenKind::Star {
                break;
            }
            if self.eat(&TokenKind::Dot).is_some() || self.eat(&TokenKind::ColonColon).is_some() {
                path.push(self.identifier("expected a name after path separator")?);
            } else {
                break;
            }
        }
        Some(path)
    }
    fn block(&mut self) -> Option<Block> {
        let open = self.expect(
            &TokenKind::LeftBrace,
            "expected opening brace to begin a block",
        )?;
        let mut statements = Vec::new();
        let mut tail = None;
        self.skip_separators();
        while !self.at(&TokenKind::RightBrace) && !self.at(&TokenKind::Eof) {
            let statement = self.statement()?;
            let (terminated, explicit_semicolon) = self.skip_statement_separators();
            if let Statement::Expression { value, .. } = statement {
                if self.at(&TokenKind::RightBrace) && !explicit_semicolon {
                    tail = Some(value);
                    break;
                }
                let span = value.span();
                statements.push(Statement::Expression { value, span });
            } else {
                statements.push(statement);
                if !self.at(&TokenKind::RightBrace) && !terminated {
                    self.error_here(
                        "CT2002",
                        "expected a newline or semicolon between statements",
                    );
                    self.synchronize_statement();
                }
            }
        }
        let close = self.expect(
            &TokenKind::RightBrace,
            "expected closing brace to end block",
        )?;
        Some(Block {
            statements,
            tail,
            span: Span::new(self.file, open.span.start, close.span.end),
        })
    }
    fn statement(&mut self) -> Option<Statement> {
        if let TokenKind::Identifier(name) = self.current().kind.clone() {
            let compound_operator = match self.peek_kind(1) {
                TokenKind::PlusEqual => Some("Add"),
                TokenKind::MinusEqual => Some("Subtract"),
                TokenKind::StarEqual => Some("Multiply"),
                TokenKind::SlashEqual => Some("Divide"),
                TokenKind::PercentEqual => Some("Remainder"),
                _ => None,
            };
            if let Some(operator) = compound_operator {
                let start = self.advance().span.start;
                self.advance();
                let value = self.expression(0)?;
                let end = value.span().end;
                return Some(Statement::CompoundAssign {
                    name,
                    operator: operator.into(),
                    value,
                    span: Span::new(self.file, start, end),
                });
            }
            if self.peek_kind(1) == &TokenKind::Equal {
                let start = self.advance().span.start;
                self.advance();
                let value = self.expression(0)?;
                let end = value.span().end;
                return Some(Statement::Assign {
                    name,
                    value,
                    span: Span::new(self.file, start, end),
                });
            }
        }
        if self.at(&TokenKind::Let) {
            let start = self.advance().span.start;
            let mutable = self.eat(&TokenKind::Mut).is_some();
            let name = self.identifier("expected a local variable name")?;
            let ty = if self.eat(&TokenKind::Colon).is_some() {
                Some(self.ty()?)
            } else {
                None
            };
            self.expect(
                &TokenKind::Equal,
                "expected equals sign in local declaration",
            )?;
            let value = self.expression(0)?;
            let end = value.span().end;
            return Some(Statement::Let {
                mutable,
                name,
                ty,
                value,
                span: Span::new(self.file, start, end),
            });
        }
        if self.at(&TokenKind::Const) {
            let start = self.advance().span.start;
            let name = self.identifier("expected a constant name")?;
            let ty = if self.eat(&TokenKind::Colon).is_some() {
                Some(self.ty()?)
            } else {
                None
            };
            self.expect(
                &TokenKind::Equal,
                "expected equals sign in constant declaration",
            )?;
            let value = self.expression(0)?;
            let end = value.span().end;
            return Some(Statement::Const {
                name,
                ty,
                value,
                span: Span::new(self.file, start, end),
            });
        }
        if self.at(&TokenKind::Return) {
            let start = self.advance().span.start;
            let value = if self.at(&TokenKind::Newline)
                || self.at(&TokenKind::Semicolon)
                || self.at(&TokenKind::RightBrace)
            {
                None
            } else {
                self.expression(0)
            };
            let end = value
                .as_ref()
                .map_or(self.previous_span().end, |expr| expr.span().end);
            return Some(Statement::Return {
                value,
                span: Span::new(self.file, start, end),
            });
        }
        if self.at(&TokenKind::Break) {
            return Some(Statement::Break(self.advance().span));
        }
        if self.at(&TokenKind::Continue) {
            return Some(Statement::Continue(self.advance().span));
        }
        if self.at(&TokenKind::LeftBrace) {
            return self.block().map(Statement::Block);
        }
        if self.at(&TokenKind::If) {
            let start = self.advance().span.start;
            self.skip_newlines();
            let condition = self.expression(0)?;
            if self.at(&TokenKind::Equal) {
                self.error_here(
                    "CT3013",
                    "assignment is not allowed in an if condition; use == for equality",
                );
                self.advance();
                let _ = self.expression(0);
            }
            self.skip_newlines();
            let then_block = self.block()?;
            self.skip_newlines();
            let else_block = if self.eat(&TokenKind::Else).is_some() {
                self.skip_newlines();
                Some(self.block()?)
            } else {
                None
            };
            let end = else_block
                .as_ref()
                .map_or(then_block.span.end, |block| block.span.end);
            return Some(Statement::If {
                condition,
                then_block,
                else_block,
                span: Span::new(self.file, start, end),
            });
        }
        if self.at(&TokenKind::While) {
            let start = self.advance().span.start;
            self.skip_newlines();
            let condition = self.expression(0)?;
            if self.at(&TokenKind::Equal) {
                self.error_here(
                    "CT3013",
                    "assignment is not allowed in a while condition; use == for equality",
                );
                self.advance();
                let _ = self.expression(0);
            }
            self.skip_newlines();
            let body = self.block()?;
            let span = Span::new(self.file, start, body.span.end);
            return Some(Statement::While {
                condition,
                body,
                span,
            });
        }
        if self.at(&TokenKind::For) {
            let start = self.advance().span.start;
            if self.eat(&TokenKind::LeftParen).is_some() {
                let initializer = if self.at(&TokenKind::Semicolon) {
                    None
                } else {
                    self.statement().map(Box::new)
                };
                self.eat(&TokenKind::Semicolon);
                let condition = if self.at(&TokenKind::Semicolon) {
                    None
                } else {
                    self.expression(0)
                };
                self.expect(
                    &TokenKind::Semicolon,
                    "expected semicolon in for-loop header",
                )?;
                let increment = if self.at(&TokenKind::RightParen) {
                    None
                } else {
                    self.statement().map(Box::new)
                };
                self.expect(
                    &TokenKind::RightParen,
                    "expected closing parenthesis in for-loop header",
                )?;
                self.skip_newlines();
                let body = self.block()?;
                let span = Span::new(self.file, start, body.span.end);
                return Some(Statement::For {
                    initializer,
                    condition,
                    increment,
                    body,
                    span,
                });
            }
            let variable = self.identifier("expected collection loop variable")?;
            self.expect(&TokenKind::In, "expected 'in' in collection for-loop")?;
            let iterable = if let TokenKind::Identifier(name) = self.current().kind.clone() {
                self.advance();
                Expr::Name(name, self.previous_span())
            } else {
                self.expression(0)?
            };
            self.skip_newlines();
            let body = self.block()?;
            let end = body.span.end;
            return Some(Statement::ForEach {
                variable,
                iterable,
                body,
                span: Span::new(self.file, start, end),
            });
        }
        if self.at(&TokenKind::Loop) {
            let start = self.advance().span.start;
            let body = self.block()?;
            let span = Span::new(self.file, start, body.span.end);
            return Some(Statement::Loop { body, span });
        }
        if matches!(self.current().kind, TokenKind::Identifier(_)) {
            let object = self.expression(0)?;
            if matches!(&object, Expr::Member { .. }) && self.eat(&TokenKind::Equal).is_some() {
                if let Expr::Member { object, name, span } = object {
                    let value = self.expression(0)?;
                    let end = value.span().end;
                    return Some(Statement::AssignMember {
                        object: *object,
                        name,
                        value,
                        span: Span::new(self.file, span.start, end),
                    });
                }
            }
            let span = object.span();
            return Some(Statement::Expression {
                value: object,
                span,
            });
        }
        let value = self.expression(0)?;
        let span = value.span();
        Some(Statement::Expression { value, span })
    }
    fn expression(&mut self, min_precedence: u8) -> Option<Expr> {
        self.skip_newlines();
        let mut left = self.prefix()?;
        loop {
            if self.at(&TokenKind::LeftParen) {
                if 14 < min_precedence {
                    break;
                }
                let start = left.span().start;
                self.advance();
                let mut arguments = Vec::new();
                self.skip_newlines();
                while !self.at(&TokenKind::RightParen) && !self.at(&TokenKind::Eof) {
                    arguments.push(self.expression(0)?);
                    self.skip_newlines();
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    self.skip_newlines();
                }
                let close = self.expect(
                    &TokenKind::RightParen,
                    "expected closing parenthesis after arguments",
                )?;
                left = Expr::Call {
                    callee: Box::new(left),
                    arguments,
                    span: Span::new(self.file, start, close.span.end),
                };
                continue;
            }
            if self.at(&TokenKind::LeftBracket) {
                if 14 < min_precedence {
                    break;
                }
                let start = left.span().start;
                self.advance();
                let index = self.expression(0)?;
                let close = self.expect(
                    &TokenKind::RightBracket,
                    "expected closing bracket after index",
                )?;
                left = Expr::Index {
                    object: Box::new(left),
                    index: Box::new(index),
                    span: Span::new(self.file, start, close.span.end),
                };
                continue;
            }
            if self.eat(&TokenKind::Question).is_some() {
                let start = left.span().start;
                let end = self.previous_span().end;
                left = Expr::Try {
                    operand: Box::new(left),
                    span: Span::new(self.file, start, end),
                };
                continue;
            }
            if self.at(&TokenKind::Dot) {
                if 14 < min_precedence {
                    break;
                }
                let start = left.span().start;
                self.advance();
                let name = self.identifier("expected a member name after dot")?;
                let end = self.previous_span().end;
                left = Expr::Member {
                    object: Box::new(left),
                    name,
                    span: Span::new(self.file, start, end),
                };
                continue;
            }
            let Some((operator, precedence)) = self.binary_operator() else {
                break;
            };
            if precedence < min_precedence {
                break;
            }
            self.advance();
            let right = self.expression(precedence + 1)?;
            let span = Span::new(self.file, left.span().start, right.span().end);
            left = Expr::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span,
            };
        }
        Some(left)
    }
    fn prefix(&mut self) -> Option<Expr> {
        let token = self.advance();
        match token.kind {
            TokenKind::Await => {
                self.diagnostics.push(Diagnostic::error(
                    "CT6003",
                    "await lowering is not implemented yet",
                    Some(token.span),
                ));
                None
            }
            TokenKind::Match => {
                let scrutinee = if let TokenKind::Identifier(name) = self.current().kind.clone() {
                    self.advance();
                    Expr::Name(name, self.previous_span())
                } else {
                    self.expression(0)?
                };
                self.skip_newlines();
                self.expect(&TokenKind::LeftBrace, "expected opening brace for match")?;
                let mut arms = Vec::new();
                self.skip_separators();
                while !self.at(&TokenKind::RightBrace) && !self.at(&TokenKind::Eof) {
                    let arm_start = self.current_span().start;
                    let pattern = if let TokenKind::Identifier(name) = self.current().kind.clone() {
                        self.advance();
                        if name == "_" {
                            MatchPattern::Wildcard
                        } else if self.eat(&TokenKind::Dot).is_some() {
                            let variant =
                                self.identifier("expected enum variant name after dot")?;
                            let mut bindings = Vec::new();
                            if self.eat(&TokenKind::LeftParen).is_some() {
                                while !self.at(&TokenKind::RightParen) && !self.at(&TokenKind::Eof)
                                {
                                    bindings
                                        .push(self.identifier("expected enum payload binding")?);
                                    if self.eat(&TokenKind::Comma).is_none() {
                                        break;
                                    }
                                }
                                self.expect(
                                    &TokenKind::RightParen,
                                    "expected closing parenthesis after enum payload pattern",
                                )?;
                            }
                            MatchPattern::EnumVariant {
                                enum_name: Some(name),
                                variant,
                                bindings,
                            }
                        } else if self.eat(&TokenKind::LeftParen).is_some() {
                            let mut bindings = Vec::new();
                            while !self.at(&TokenKind::RightParen) && !self.at(&TokenKind::Eof) {
                                bindings.push(self.identifier("expected enum payload binding")?);
                                if self.eat(&TokenKind::Comma).is_none() {
                                    break;
                                }
                            }
                            self.expect(
                                &TokenKind::RightParen,
                                "expected closing parenthesis after enum payload pattern",
                            )?;
                            MatchPattern::EnumVariant {
                                enum_name: None,
                                variant: name,
                                bindings,
                            }
                        } else {
                            MatchPattern::Binding(name)
                        }
                    } else {
                        MatchPattern::Literal(self.expression(0)?)
                    };
                    let guard = if self.eat(&TokenKind::If).is_some() {
                        Some(self.expression(0)?)
                    } else {
                        None
                    };
                    self.expect(&TokenKind::FatArrow, "expected => in match arm")?;
                    let body = self.expression(0)?;
                    let arm_span = Span::new(self.file, arm_start, body.span().end);
                    arms.push(MatchArm {
                        pattern,
                        guard,
                        body,
                        span: arm_span,
                    });
                    self.skip_separators();
                    if self.eat(&TokenKind::Comma).is_some() {
                        self.skip_separators();
                    }
                }
                let close =
                    self.expect(&TokenKind::RightBrace, "expected closing brace for match")?;
                Some(Expr::Match {
                    scrutinee: Box::new(scrutinee),
                    arms,
                    span: Span::new(self.file, token.span.start, close.span.end),
                })
            }
            TokenKind::Identifier(name) => {
                if self.at(&TokenKind::LeftBrace) {
                    self.advance();
                    let mut fields = Vec::new();
                    self.skip_separators();
                    while !self.at(&TokenKind::RightBrace) && !self.at(&TokenKind::Eof) {
                        let field_name = self.identifier("expected struct field name")?;
                        self.expect(
                            &TokenKind::Colon,
                            "expected colon before struct field value",
                        )?;
                        let value = self.expression(0)?;
                        fields.push((field_name, value));
                        self.skip_separators();
                        if self.eat(&TokenKind::Comma).is_some() {
                            self.skip_separators();
                        }
                    }
                    let close = self.expect(
                        &TokenKind::RightBrace,
                        "expected closing brace for struct literal",
                    )?;
                    Some(Expr::StructLiteral {
                        name,
                        fields,
                        span: Span::new(self.file, token.span.start, close.span.end),
                    })
                } else {
                    Some(Expr::Name(name, token.span))
                }
            }
            TokenKind::Integer(value) => Some(Expr::Integer(value, token.span)),
            TokenKind::Float(value) => Some(Expr::Float(value, token.span)),
            TokenKind::String(value) => Some(Expr::String(value, token.span)),
            TokenKind::True => Some(Expr::Boolean(true, token.span)),
            TokenKind::False => Some(Expr::Boolean(false, token.span)),
            TokenKind::Minus | TokenKind::Bang | TokenKind::Tilde | TokenKind::Ampersand => {
                let operator = match token.kind {
                    TokenKind::Minus => UnaryOperator::Negate,
                    TokenKind::Bang => UnaryOperator::Not,
                    TokenKind::Tilde => UnaryOperator::BitNot,
                    _ => UnaryOperator::Borrow,
                };
                let operand = self.expression(13)?;
                let span = Span::new(self.file, token.span.start, operand.span().end);
                Some(Expr::Unary {
                    operator,
                    operand: Box::new(operand),
                    span,
                })
            }
            TokenKind::LeftBracket => {
                let mut elements = Vec::new();
                self.skip_separators();
                while !self.at(&TokenKind::RightBracket) && !self.at(&TokenKind::Eof) {
                    elements.push(self.expression(0)?);
                    self.skip_separators();
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    self.skip_separators();
                }
                let close = self.expect(
                    &TokenKind::RightBracket,
                    "expected closing bracket after array literal",
                )?;
                Some(Expr::ArrayLiteral {
                    elements,
                    span: Span::new(self.file, token.span.start, close.span.end),
                })
            }
            TokenKind::LeftParen => {
                let value = self.expression(0)?;
                self.expect(
                    &TokenKind::RightParen,
                    "expected closing parenthesis after expression",
                )?;
                Some(value)
            }
            _ => {
                self.diagnostics.push(Diagnostic::error(
                    "CT2003",
                    "expected an expression",
                    Some(token.span),
                ));
                None
            }
        }
    }
    fn binary_operator(&self) -> Option<(BinaryOperator, u8)> {
        Some(match &self.current().kind {
            TokenKind::QuestionQuestion => (BinaryOperator::Coalesce, 1),
            TokenKind::OrOr => (BinaryOperator::LogicalOr, 2),
            TokenKind::AndAnd => (BinaryOperator::LogicalAnd, 3),
            TokenKind::Pipe => (BinaryOperator::BitOr, 4),
            TokenKind::Caret => (BinaryOperator::BitXor, 5),
            TokenKind::Ampersand => (BinaryOperator::BitAnd, 6),
            TokenKind::EqualEqual => (BinaryOperator::Equal, 7),
            TokenKind::BangEqual => (BinaryOperator::NotEqual, 7),
            TokenKind::Less => (BinaryOperator::Less, 8),
            TokenKind::LessEqual => (BinaryOperator::LessEqual, 8),
            TokenKind::Greater => (BinaryOperator::Greater, 8),
            TokenKind::GreaterEqual => (BinaryOperator::GreaterEqual, 8),
            TokenKind::ShiftLeft => (BinaryOperator::ShiftLeft, 9),
            TokenKind::ShiftRight => (BinaryOperator::ShiftRight, 9),
            TokenKind::Plus => (BinaryOperator::Add, 10),
            TokenKind::Minus => (BinaryOperator::Subtract, 10),
            TokenKind::Star => (BinaryOperator::Multiply, 11),
            TokenKind::Slash => (BinaryOperator::Divide, 11),
            TokenKind::Percent => (BinaryOperator::Remainder, 11),
            _ => return None,
        })
    }
    fn identifier(&mut self, message: &'static str) -> Option<String> {
        match self.current().kind.clone() {
            TokenKind::Identifier(name) => {
                self.advance();
                Some(name)
            }
            _ => {
                self.error_here("CT2004", message);
                None
            }
        }
    }
    fn expect(&mut self, kind: &TokenKind, message: &'static str) -> Option<Token> {
        if self.at(kind) {
            Some(self.advance())
        } else {
            self.error_here("CT2005", message);
            None
        }
    }
    fn eat(&mut self, kind: &TokenKind) -> Option<Token> {
        if self.at(kind) {
            Some(self.advance())
        } else {
            None
        }
    }
    fn at(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.current().kind) == std::mem::discriminant(kind)
    }
    fn peek_kind(&self, distance: usize) -> &TokenKind {
        &self.tokens[(self.cursor + distance).min(self.tokens.len() - 1)].kind
    }
    fn current(&self) -> &Token {
        &self.tokens[self.cursor.min(self.tokens.len() - 1)]
    }
    fn current_span(&self) -> Span {
        self.current().span
    }
    fn previous_span(&self) -> Span {
        self.tokens[self.cursor.saturating_sub(1)].span
    }
    fn advance(&mut self) -> Token {
        let token = self.current().clone();
        if !self.at(&TokenKind::Eof) {
            self.cursor += 1;
        }
        token
    }
    fn skip_newlines(&mut self) {
        while self.at(&TokenKind::Newline) {
            self.advance();
        }
    }
    fn skip_separators(&mut self) -> bool {
        self.skip_statement_separators().0
    }
    fn skip_statement_separators(&mut self) -> (bool, bool) {
        let mut found = false;
        let mut explicit_semicolon = false;
        while self.at(&TokenKind::Newline) || self.at(&TokenKind::Semicolon) {
            if self.at(&TokenKind::Semicolon) {
                explicit_semicolon = true;
            }
            self.advance();
            found = true;
        }
        (found, explicit_semicolon)
    }
    fn finish_declaration(&mut self) {
        self.skip_separators();
    }
    fn error_here(&mut self, code: &'static str, message: &'static str) {
        self.diagnostics
            .push(Diagnostic::error(code, message, Some(self.current_span())));
    }
    fn synchronize_statement(&mut self) {
        while !self.at(&TokenKind::Eof) && !self.at(&TokenKind::RightBrace) {
            if self.skip_separators() {
                return;
            }
            self.advance();
        }
    }
    fn synchronize_top_level(&mut self) {
        while !self.at(&TokenKind::Eof) {
            if self.at(&TokenKind::Fn) || self.at(&TokenKind::Module) || self.at(&TokenKind::Import)
            {
                return;
            }
            if self.skip_separators() {
                return;
            }
            self.advance();
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TraitDeclaration {
    pub name: String,
    pub associated_types: Vec<String>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InterfaceDeclaration {
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImplDeclaration {
    pub trait_name: String,
    pub target: Type,
    pub associated_bindings: Vec<(String, Type)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructField {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructDeclaration {
    pub name: String,
    pub fields: Vec<StructField>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumDeclaration {
    pub name: String,
    pub variants: Vec<EnumVariant>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumVariant {
    pub name: String,
    pub payload: Vec<Type>,
    pub span: Span,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_a_function_with_a_local_and_return() {
        let result = parse(
            FileId(0),
            "fn main() -> i32 {\n let answer: i32 = 40 + 2\n return answer\n}\n",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(result.program.functions.len(), 1);
        assert_eq!(result.program.functions[0].name, "main");
        assert_eq!(result.program.functions[0].body.statements.len(), 2);
    }
    #[test]
    fn preserves_a_tail_expression_before_a_closing_brace_on_the_next_line() {
        let result = parse(FileId(0), "fn value() -> i32 {\n 42\n}\n");
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert!(result.program.functions[0].body.tail.is_some());
    }
    #[test]
    fn parses_module_imports_and_generic_parameter_types() {
        let result = parse(
            FileId(0),
            "module demo.app\nimport demo.math as math\nfn id<T>(T value) { value }\n",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(
            result.program.module,
            Some(vec!["demo".into(), "app".into()])
        );
        assert_eq!(result.program.imports.len(), 1);
        assert_eq!(result.program.functions.len(), 1);
    }
    #[test]
    fn parses_nominal_struct_literals() {
        let result = parse(
            FileId(0),
            "struct Vector2 { i32 x i32 y }
fn main() { let p = Vector2 { x: 10, y: 20 } }",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(result.program.structs.len(), 1);
    }

    #[test]
    fn parses_array_index_expressions() {
        let result = parse(FileId(0), "fn main() { let value = numbers[0] }");
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert!(result.program.functions.len() == 1);
    }

    #[test]
    fn parses_vector_generic_types() {
        let result = parse(
            FileId(0),
            "fn main() { let values: Vector<i32> = [1, 2, 3] }",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    }

    #[test]
    fn parses_array_literals_and_fixed_array_types() {
        let result = parse(
            FileId(0),
            "fn main() { let values: Array<i32, 3> = [10, 20, 30] }",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(result.program.functions.len(), 1);
    }

    #[test]
    fn parses_associated_type_declarations() {
        let result = parse(FileId(0), "trait Container { type Item }");
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(result.program.traits.len(), 1);
        assert_eq!(
            result.program.traits[0].associated_types,
            vec!["Item".to_owned()]
        );
    }

    #[test]
    fn parses_associated_type_bindings() {
        let result = parse(
            FileId(0),
            "trait Container { type Item }
impl Container for i32 { type Item = i64 }",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(result.program.impls.len(), 1);
        assert_eq!(result.program.impls[0].associated_bindings.len(), 1);
        assert_eq!(result.program.impls[0].associated_bindings[0].0, "Item");
    }

    #[test]
    fn parses_trait_impl_declarations() {
        let result = parse(
            FileId(0),
            "trait Numeric {}
impl Numeric for i32 { }",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(result.program.impls.len(), 1);
        assert_eq!(result.program.impls[0].trait_name, "Numeric");
    }

    #[test]
    fn parses_postfix_try_expression() {
        let result = parse(
            FileId(0),
            "fn maybe() -> Optional<i32> { Empty }
fn main() { let value = maybe()? }",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    }

    #[test]
    fn parses_payload_enum_and_enum_match_patterns() {
        let result = parse(
            FileId(0),
            "enum NetworkState { Disconnected, Connecting(String), Connected(i32) }
fn main(NetworkState state) { match state { NetworkState.Connecting(address) => 1, _ => 0 } }",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(result.program.enums.len(), 1);
        assert_eq!(result.program.enums[0].variants.len(), 3);
        assert_eq!(result.program.enums[0].variants[1].payload.len(), 1);
    }

    #[test]
    fn parses_enum_and_match_lowering_foundation() {
        let enum_result = parse(FileId(0), "enum State { Idle, Running, Dead }");
        assert!(
            enum_result.diagnostics.is_empty(),
            "{:?}",
            enum_result.diagnostics
        );
        assert_eq!(enum_result.program.enums.len(), 1);

        let match_result = parse(FileId(0), "fn main() { match state { 1 => 10, _ => 20 } }");
        assert!(
            match_result.diagnostics.is_empty(),
            "{:?}",
            match_result.diagnostics
        );
        assert_eq!(match_result.program.functions.len(), 1);
    }

    #[test]
    fn parses_nominal_struct_declarations() {
        let result = parse(FileId(0), "struct Vector2 { i32 x i32 y }");
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(result.program.structs.len(), 1);
        assert_eq!(result.program.structs[0].name, "Vector2");
        assert_eq!(result.program.structs[0].fields.len(), 2);
    }

    #[test]
    fn rejects_unimplemented_comptime_macro_and_reflection() {
        for (source, code) in [
            ("comptime fn calculate() {}", "CT6004"),
            ("macro repeat() {}", "CT6005"),
            ("reflect Player", "CT6006"),
        ] {
            let result = parse(FileId(0), source);
            assert!(
                result
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == code)
            );
        }
    }

    #[test]
    fn rejects_unimplemented_async_and_await() {
        let async_result = parse(FileId(0), "async fn download() {}");
        assert!(
            async_result
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT6001")
        );
        let await_result = parse(FileId(0), "fn main() { await download() }");
        assert!(
            await_result
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "CT6003")
        );
    }

    #[test]
    fn parses_control_flow_and_assignment() {
        let result = parse(
            FileId(0),
            "fn main() -> i32 {\n let mut x: i32 = 56\n if x == 56 { x = 57 } else { println(\"bad\") }\n while x < 60 { x = x + 1 }\n loop { break }\n return x\n}",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        let statements = &result.program.functions[0].body.statements;
        assert!(matches!(statements.last(), Some(Statement::Return { .. })));
        assert!(
            statements
                .iter()
                .any(|statement| matches!(statement, Statement::If { .. }))
        );
        assert!(
            statements
                .iter()
                .any(|statement| matches!(statement, Statement::While { .. }))
        );
        assert!(
            statements
                .iter()
                .any(|statement| matches!(statement, Statement::Loop { .. }))
        );
    }
    #[test]
    fn parses_collection_for_loops() {
        let result = parse(
            FileId(0),
            "fn main() { for value in values { println(value) } }",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert!(
            result.program.functions[0]
                .body
                .statements
                .iter()
                .any(|statement| {
                    matches!(statement, Statement::ForEach { variable, .. } if variable == "value")
                })
        );
    }

    #[test]
    fn malformed_control_flow_does_not_panic() {
        for source in [
            "fn main() { if ",
            "fn main() { while true {",
            "fn main() { loop ",
            "fn main() { let mut x: i32 = ",
            "/* unterminated",
            "fn main() { println(\"unterminated) }",
        ] {
            let result = parse(FileId(0), source);
            assert!(
                !result.diagnostics.is_empty()
                    || !result.program.functions.is_empty()
                    || source.is_empty(),
                "malformed source returned without a diagnostic or recoverable AST: {source:?}"
            );
        }
    }
    #[test]
    fn deterministic_parser_stress_tests() {
        let alphabet = [
            "{", "}", "(", ")", "[", "]", ";", "=", "é", "猫", "\0", "//", "/*",
        ];
        for length in 0..128 {
            let mut source = String::new();
            for index in 0..length {
                source.push_str(alphabet[(index * 17 + length) % alphabet.len()]);
            }
            let _ = parse(FileId(0), &source);
        }
    }
    #[test]
    fn parses_v03_trait_interface_and_where_constraints() {
        let result = parse(
            FileId(0),
            "trait Numeric {}\ninterface Serializable {}\nfn add<T>(T a, T b) -> T where T: Numeric { return a }",
        );
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        assert_eq!(result.program.traits.len(), 1);
        assert_eq!(result.program.interfaces.len(), 1);
        assert_eq!(result.program.functions[0].constraints, vec!["T: Numeric"]);
    }
}
