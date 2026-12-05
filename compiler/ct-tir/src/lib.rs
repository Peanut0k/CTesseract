use ct_source::Span;
use ct_types::Type;

#[derive(Debug, Clone, PartialEq)]
pub enum TirLiteral {
    Integer(String),
    Float(String),
    String(String),
    Boolean(bool),
}

#[derive(Debug, Clone, PartialEq)]
pub enum TirExpr {
    Literal {
        value: TirLiteral,
        ty: Type,
        span: Span,
    },
    Name {
        name: String,
        ty: Type,
        span: Span,
    },
    Unary {
        operator: String,
        operand: Box<TirExpr>,
        ty: Type,
        span: Span,
    },
    Binary {
        left: Box<TirExpr>,
        operator: String,
        right: Box<TirExpr>,
        ty: Type,
        span: Span,
    },
    Call {
        callee: Box<TirExpr>,
        arguments: Vec<TirExpr>,
        ty: Type,
        span: Span,
    },
    Member {
        object: Box<TirExpr>,
        name: String,
        ty: Type,
        span: Span,
    },
    StructLiteral {
        name: String,
        fields: Vec<(String, TirExpr)>,
        ty: Type,
        span: Span,
    },
    ArrayLiteral {
        elements: Vec<TirExpr>,
        ty: Type,
        span: Span,
    },
    Index {
        object: Box<TirExpr>,
        index: Box<TirExpr>,
        ty: Type,
        span: Span,
    },
    Try {
        operand: Box<TirExpr>,
        ty: Type,
        span: Span,
    },
    Match {
        scrutinee: Box<TirExpr>,
        arms: Vec<TirMatchArm>,
        ty: Type,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct TirMatchArm {
    pub pattern: TirMatchPattern,
    pub guard: Option<TirExpr>,
    pub body: TirExpr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TirMatchPattern {
    Wildcard,
    Binding(String),
    Literal(TirLiteral),
    EnumVariant {
        enum_name: Option<String>,
        variant: String,
        bindings: Vec<String>,
    },
}

impl TirExpr {
    pub fn ty(&self) -> &Type {
        match self {
            TirExpr::Literal { ty, .. }
            | TirExpr::Name { ty, .. }
            | TirExpr::Unary { ty, .. }
            | TirExpr::Binary { ty, .. }
            | TirExpr::Call { ty, .. }
            | TirExpr::Member { ty, .. }
            | TirExpr::StructLiteral { ty, .. }
            | TirExpr::Try { ty, .. }
            | TirExpr::Index { ty, .. }
            | TirExpr::ArrayLiteral { ty, .. }
            | TirExpr::Match { ty, .. } => ty,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifetimeState {
    Valid,
    Dangling,
    Escaping,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifetimeMetadata {
    pub name: String,
    pub state: LifetimeState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonomorphizationKey {
    pub function: String,
    pub substitutions: Vec<(String, Type)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TirLet {
    pub name: String,
    pub mutable: bool,
    pub ty: Type,
    pub value: TirExpr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TirStatement {
    Let(TirLet),
    Const {
        name: String,
        ty: Type,
        value: TirExpr,
        span: Span,
    },
    Return {
        value: Option<TirExpr>,
        span: Span,
    },
    If {
        condition: TirExpr,
        then_block: TirBlock,
        else_block: Option<TirBlock>,
        span: Span,
    },
    While {
        condition: TirExpr,
        body: TirBlock,
        span: Span,
    },
    ForEach {
        variable: String,
        iterable: TirExpr,
        body: TirBlock,
        span: Span,
    },
    For {
        initializer: Option<Box<TirStatement>>,
        condition: Option<TirExpr>,
        increment: Option<Box<TirStatement>>,
        body: TirBlock,
        span: Span,
    },
    Loop {
        body: TirBlock,
        span: Span,
    },
    Assign {
        name: String,
        value: TirExpr,
        span: Span,
    },
    CompoundAssign {
        name: String,
        operator: String,
        value: TirExpr,
        span: Span,
    },
    AssignMember {
        object: TirExpr,
        name: String,
        value: TirExpr,
        span: Span,
    },
    Expression {
        value: TirExpr,
        span: Span,
    },
    Block(TirBlock),
    Break(Span),
    Continue(Span),
}

#[derive(Debug, Clone, PartialEq)]
pub struct TirDestructor {
    pub owner: String,
    pub cleanup: Vec<TirStatement>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TirConstructor {
    pub owner: String,
    pub initialized_fields: Vec<String>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TirBlock {
    pub statements: Vec<TirStatement>,
    pub tail: Option<TirExpr>,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TirStructField {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TirStruct {
    pub name: String,
    pub fields: Vec<TirStructField>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TirParameter {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncState {
    Unsupported,
    StateMachineReady,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskMetadata {
    pub send: bool,
    pub sync: bool,
    pub async_state: AsyncState,
}

impl Default for TaskMetadata {
    fn default() -> Self {
        Self {
            send: false,
            sync: false,
            async_state: AsyncState::Unsupported,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TirFunction {
    pub lifetimes: Vec<LifetimeMetadata>,
    pub monomorphization: Option<MonomorphizationKey>,
    pub task: TaskMetadata,
    pub name: String,
    pub parameters: Vec<TirParameter>,
    pub return_type: Type,
    pub body: TirBlock,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimitiveLayout {
    pub size_bits: u16,
    pub align_bits: u16,
}

impl PrimitiveLayout {
    pub const fn bits(size_bits: u16, align_bits: u16) -> Self {
        Self {
            size_bits,
            align_bits,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateLayout {
    Unfrozen,
    Frozen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateKind {
    Struct,
    Enum,
    Array,
    Vector,
    Optional,
    Result,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AggregateLayoutMetadata {
    pub kind: AggregateKind,
    pub layout: AggregateLayout,
    pub repr_c: bool,
}

pub const fn aggregate_layout(kind: AggregateKind) -> AggregateLayoutMetadata {
    match kind {
        AggregateKind::Struct => AggregateLayoutMetadata {
            kind,
            layout: AggregateLayout::Unfrozen,
            repr_c: false,
        },
        AggregateKind::Enum => AggregateLayoutMetadata {
            kind,
            layout: AggregateLayout::Unfrozen,
            repr_c: false,
        },
        AggregateKind::Array => AggregateLayoutMetadata {
            kind,
            layout: AggregateLayout::Frozen,
            repr_c: true,
        },
        AggregateKind::Vector => AggregateLayoutMetadata {
            kind,
            layout: AggregateLayout::Unfrozen,
            repr_c: false,
        },
        AggregateKind::Optional => AggregateLayoutMetadata {
            kind,
            layout: AggregateLayout::Unfrozen,
            repr_c: false,
        },
        AggregateKind::Result => AggregateLayoutMetadata {
            kind,
            layout: AggregateLayout::Unfrozen,
            repr_c: false,
        },
    }
}

pub fn primitive_layout(ty: &Type) -> Option<PrimitiveLayout> {
    match ty {
        Type::Bool => Some(PrimitiveLayout::bits(8, 8)),
        Type::I8 | Type::U8 => Some(PrimitiveLayout::bits(8, 8)),
        Type::I16 | Type::U16 => Some(PrimitiveLayout::bits(16, 16)),
        Type::I32 | Type::U32 => Some(PrimitiveLayout::bits(32, 32)),
        Type::I64 | Type::U64 => Some(PrimitiveLayout::bits(64, 64)),
        Type::I128 | Type::U128 => Some(PrimitiveLayout::bits(128, 128)),
        Type::F32 => Some(PrimitiveLayout::bits(32, 32)),
        Type::F64 => Some(PrimitiveLayout::bits(64, 64)),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiKind {
    BootstrapGccC,
    NormativeTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbiMetadata {
    pub kind: AbiKind,
    pub stable: bool,
}

impl Default for AbiMetadata {
    fn default() -> Self {
        Self {
            kind: AbiKind::BootstrapGccC,
            stable: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TirProgram {
    pub abi: AbiMetadata,
    pub structs: Vec<TirStruct>,
    pub constructors: Vec<TirConstructor>,
    pub destructors: Vec<TirDestructor>,
    pub functions: Vec<TirFunction>,
}

pub fn verify(program: &TirProgram) -> bool {
    program
        .functions
        .iter()
        .all(|function| verify_block(&function.body))
}

fn verify_block(block: &TirBlock) -> bool {
    if block
        .tail
        .as_ref()
        .is_some_and(|expr| expr.ty() == &Type::Never)
    {
        return false;
    }
    block.statements.iter().all(|statement| match statement {
        TirStatement::Let(binding) => binding.ty != Type::Never,
        TirStatement::Const { ty, .. } => ty != &Type::Never,
        TirStatement::Return { value, .. } => {
            value.as_ref().is_none_or(|expr| expr.ty() != &Type::Never)
        }
        TirStatement::Expression { value, .. } => value.ty() != &Type::Never,
        TirStatement::If {
            condition,
            then_block,
            else_block,
            ..
        } => {
            condition.ty() == &Type::Bool
                && verify_block(then_block)
                && else_block.as_ref().is_none_or(verify_block)
        }
        TirStatement::While {
            condition, body, ..
        } => condition.ty() == &Type::Bool && verify_block(body),
        TirStatement::For {
            condition, body, ..
        } => {
            condition
                .as_ref()
                .is_none_or(|expr| expr.ty() == &Type::Bool)
                && verify_block(body)
        }
        TirStatement::ForEach { iterable, body, .. } => {
            matches!(iterable.ty(), Type::Array(_, _) | Type::Vector(_)) && verify_block(body)
        }
        TirStatement::Loop { body, .. } => verify_block(body),
        TirStatement::Assign { value, .. } => value.ty() != &Type::Never,
        TirStatement::CompoundAssign { value, .. } => value.ty() != &Type::Never,
        TirStatement::AssignMember { object, value, .. } => {
            object.ty() != &Type::Never && value.ty() != &Type::Never
        }
        TirStatement::Block(block) => verify_block(block),
        TirStatement::Break(_) | TirStatement::Continue(_) => true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span() -> Span {
        Span::empty(ct_source::FileId(0), 0)
    }

    fn bool_literal() -> TirExpr {
        TirExpr::Literal {
            value: TirLiteral::Boolean(true),
            ty: Type::Bool,
            span: span(),
        }
    }

    #[test]
    fn lifetime_and_monomorphization_metadata_are_available() {
        let lifetime = LifetimeMetadata {
            name: "value".into(),
            state: LifetimeState::Valid,
        };
        assert_eq!(lifetime.state, LifetimeState::Valid);
        let key = MonomorphizationKey {
            function: "id".into(),
            substitutions: vec![("T".into(), Type::I32)],
        };
        assert_eq!(key.substitutions.len(), 1);
    }

    #[test]
    fn task_metadata_defaults_to_unsupported_async() {
        let task = TaskMetadata::default();
        assert!(!task.send);
        assert!(!task.sync);
        assert_eq!(task.async_state, AsyncState::Unsupported);
    }

    #[test]

    fn aggregate_layout_metadata_distinguishes_frozen_and_unfrozen() {
        assert_eq!(
            aggregate_layout(AggregateKind::Array).layout,
            AggregateLayout::Frozen
        );
        assert_eq!(
            aggregate_layout(AggregateKind::Struct).layout,
            AggregateLayout::Unfrozen
        );
        assert_eq!(
            aggregate_layout(AggregateKind::Enum).layout,
            AggregateLayout::Unfrozen
        );
        assert_eq!(
            aggregate_layout(AggregateKind::Optional).layout,
            AggregateLayout::Unfrozen
        );
        assert_eq!(
            aggregate_layout(AggregateKind::Result).layout,
            AggregateLayout::Unfrozen
        );
    }

    #[test]
    fn primitive_layout_metadata_is_fixed() {
        assert_eq!(
            primitive_layout(&Type::I32),
            Some(PrimitiveLayout::bits(32, 32))
        );
        assert_eq!(
            primitive_layout(&Type::F64),
            Some(PrimitiveLayout::bits(64, 64))
        );
        assert_eq!(primitive_layout(&Type::String), None);
    }

    #[test]
    fn verifies_nested_control_flow() {
        let nested = TirBlock {
            statements: vec![TirStatement::If {
                condition: bool_literal(),
                then_block: TirBlock {
                    statements: vec![],
                    tail: None,
                    ty: Type::Void,
                    span: span(),
                },
                else_block: None,
                span: span(),
            }],
            tail: None,
            ty: Type::Void,
            span: span(),
        };
        let program = TirProgram {
            abi: AbiMetadata {
                kind: AbiKind::BootstrapGccC,
                stable: false,
            },
            structs: vec![],
            constructors: vec![],
            destructors: vec![],
            functions: vec![TirFunction {
                lifetimes: Vec::new(),
                monomorphization: None,
                task: TaskMetadata::default(),
                name: "main".into(),
                parameters: vec![],
                return_type: Type::Void,
                body: nested,
                span: span(),
            }],
        };
        assert!(verify(&program));
    }

    #[test]
    fn rejects_never_expression_in_expression_statement() {
        let program = TirProgram {
            abi: AbiMetadata {
                kind: AbiKind::BootstrapGccC,
                stable: false,
            },
            structs: vec![],
            constructors: vec![],
            destructors: vec![],
            functions: vec![TirFunction {
                lifetimes: Vec::new(),
                monomorphization: None,
                task: TaskMetadata::default(),
                name: "main".into(),
                parameters: vec![],
                return_type: Type::Void,
                body: TirBlock {
                    statements: vec![TirStatement::Expression {
                        value: TirExpr::Literal {
                            value: TirLiteral::Integer("0".into()),
                            ty: Type::Never,
                            span: span(),
                        },
                        span: span(),
                    }],
                    tail: None,
                    ty: Type::Void,
                    span: span(),
                },
                span: span(),
            }],
        };
        assert!(!verify(&program));
    }
}
