use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Never,
    Void,
    Bool,
    I8,
    I16,
    I32,
    I64,
    I128,
    U8,
    U16,
    U32,
    U64,
    U128,
    F32,
    F64,
    Char,
    String,
    Named(String),
    Reference { mutable: bool, inner: Box<Type> },
    Generic(String),
    Error,
}

impl Type {
    pub fn from_name(name: &str) -> Self {
        match name {
            "never" => Self::Never,
            "void" => Self::Void,
            "bool" => Self::Bool,
            "i8" => Self::I8,
            "i16" => Self::I16,
            "i32" => Self::I32,
            "i64" => Self::I64,
            "i128" => Self::I128,
            "u8" => Self::U8,
            "u16" => Self::U16,
            "u32" => Self::U32,
            "u64" => Self::U64,
            "u128" => Self::U128,
            "f32" => Self::F32,
            "f64" => Self::F64,
            "char" => Self::Char,
            "String" => Self::String,
            other => Self::Named(other.to_owned()),
        }
    }

    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
                | Self::I128
                | Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
                | Self::U128
                | Self::F32
                | Self::F64
        )
    }

    pub fn is_integer(&self) -> bool {
        matches!(
            self,
            Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
                | Self::I128
                | Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
                | Self::U128
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct TypeEnvironment {
    substitutions: HashMap<String, Type>,
}

impl TypeEnvironment {
    pub fn bind(&mut self, name: impl Into<String>, ty: Type) {
        self.substitutions.insert(name.into(), ty);
    }

    pub fn resolve(&self, name: &str) -> Option<&Type> {
        self.substitutions.get(name)
    }

    pub fn substitute(&self, ty: &Type) -> Type {
        match ty {
            Type::Generic(name) | Type::Named(name) => {
                self.resolve(name).cloned().unwrap_or_else(|| ty.clone())
            }
            Type::Reference { mutable, inner } => Type::Reference {
                mutable: *mutable,
                inner: Box::new(self.substitute(inner)),
            },
            other => other.clone(),
        }
    }
}
