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
    Array(Box<Type>, Option<u64>),
    Vector(Box<Type>),
    Optional(Box<Type>),
    Result(Box<Type>, Box<Type>),
    Shared(Box<Type>),
    Weak(Box<Type>),
    Future(Box<Type>),
    Task(Box<Type>),
    Sendable,
    Syncable,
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
            Type::Array(inner, length) => Type::Array(Box::new(self.substitute(inner)), *length),
            Type::Vector(inner) => Type::Vector(Box::new(self.substitute(inner))),
            Type::Optional(inner) => Type::Optional(Box::new(self.substitute(inner))),
            Type::Result(ok, err) => Type::Result(
                Box::new(self.substitute(ok)),
                Box::new(self.substitute(err)),
            ),
            Type::Reference { mutable, inner } => Type::Reference {
                mutable: *mutable,
                inner: Box::new(self.substitute(inner)),
            },
            other => other.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Constraint {
    Any,
    Numeric,
    Integer,
    Signed,
    Unsigned,
    Trait(String),
    Interface(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssociatedType {
    pub name: String,
    pub required: bool,
    pub default: Option<Type>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitModel {
    pub name: String,
    pub associated_types: Vec<AssociatedType>,
    pub requirements: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceModel {
    pub name: String,
    pub requirements: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuralType {
    pub name: String,
    pub fields: Vec<(String, Type)>,
}

impl StructuralType {
    pub fn compatible_with(&self, required: &StructuralType) -> bool {
        required.fields.iter().all(|(name, ty)| {
            self.fields
                .iter()
                .any(|(candidate, candidate_ty)| candidate == name && candidate_ty == ty)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComptimeCapability {
    pub name: String,
    pub authorized: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompileTimeEnvironment {
    pub filesystem: bool,
    pub network: bool,
    pub process: bool,
    pub environment: bool,
}

impl CompileTimeEnvironment {
    pub fn isolated() -> Self {
        Self::default()
    }
    pub fn can_external_operation(&self, name: &str) -> bool {
        match name {
            "fs" | "filesystem" => self.filesystem,
            "network" | "net" => self.network,
            "process" | "env" => self.process || self.environment,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConversionPriority {
    Unsafe = 0,
    Explicit = 1,
    Generic = 2,
    Implicit = 3,
    Identity = 4,
    Exact = 5,
}

pub fn conversion_priority(source: &Type, target: &Type) -> Option<ConversionPriority> {
    if source == target {
        return Some(ConversionPriority::Exact);
    }
    if source == &Type::F32 && target == &Type::F64 {
        return Some(ConversionPriority::Identity);
    }
    if source.is_numeric() && target.is_numeric() {
        return Some(ConversionPriority::Implicit);
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssociatedBinding {
    pub trait_name: String,
    pub target: Type,
    pub associated_name: String,
    pub resolved_type: Type,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssociatedTypeResolver {
    bindings: HashMap<(String, String), HashMap<String, Type>>,
}

impl AssociatedTypeResolver {
    pub fn bind(
        &mut self,
        trait_name: impl Into<String>,
        target: Type,
        associated_name: impl Into<String>,
        resolved_type: Type,
    ) -> Result<(), &'static str> {
        let trait_name = trait_name.into();
        let associated_name = associated_name.into();
        let target_key = format!("{:?}", target);
        let target_bindings = self.bindings.entry((trait_name, target_key)).or_default();
        if let Some(existing) = target_bindings.get(&associated_name) {
            if existing != &resolved_type {
                return Err("ambiguous associated type binding");
            }
        }
        target_bindings.insert(associated_name, resolved_type);
        Ok(())
    }

    pub fn resolve_or(
        &self,
        trait_name: &str,
        target: &Type,
        associated_name: &str,
    ) -> Result<&Type, &'static str> {
        self.resolve(trait_name, target, associated_name)
            .ok_or("associated type has no concrete implementation")
    }

    pub fn bindings_for(&self, trait_name: &str, target: &Type) -> Vec<(&str, &Type)> {
        let target_key = format!("{:?}", target);
        self.bindings
            .get(&(trait_name.to_owned(), target_key))
            .map(|bindings| {
                bindings
                    .iter()
                    .map(|(name, ty)| (name.as_str(), ty))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn resolve(&self, trait_name: &str, target: &Type, associated_name: &str) -> Option<&Type> {
        let target_key = format!("{:?}", target);
        self.bindings
            .get(&(trait_name.to_owned(), target_key))
            .and_then(|bindings| bindings.get(associated_name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enumerates_and_resolves_associated_types() {
        let mut resolver = AssociatedTypeResolver::default();
        resolver
            .bind("Container", Type::I32, "Item", Type::I64)
            .unwrap();
        assert_eq!(
            resolver.resolve_or("Container", &Type::I32, "Item"),
            Ok(&Type::I64)
        );
        assert!(
            resolver
                .resolve_or("Container", &Type::I32, "Missing")
                .is_err()
        );
        assert_eq!(resolver.bindings_for("Container", &Type::I32).len(), 1);
    }

    #[test]
    fn resolves_and_rejects_associated_type_bindings() {
        let mut resolver = AssociatedTypeResolver::default();
        assert!(
            resolver
                .bind("Container", Type::I32, "Item", Type::I64)
                .is_ok()
        );
        assert_eq!(
            resolver.resolve("Container", &Type::I32, "Item"),
            Some(&Type::I64)
        );
        assert_eq!(
            resolver
                .bind("Container", Type::I32, "Item", Type::U32)
                .unwrap_err(),
            "ambiguous associated type binding"
        );
    }

    #[test]
    fn exact_and_implicit_conversion_priority_is_ordered() {
        assert_eq!(
            conversion_priority(&Type::I32, &Type::I32),
            Some(ConversionPriority::Exact)
        );
        assert_eq!(
            conversion_priority(&Type::F32, &Type::F64),
            Some(ConversionPriority::Identity)
        );
        assert_eq!(
            conversion_priority(&Type::I32, &Type::I64),
            Some(ConversionPriority::Implicit)
        );
    }

    #[test]
    fn generic_environment_substitutes_nested_types() {
        let mut environment = TypeEnvironment::default();
        environment.bind("T", Type::I32);
        assert_eq!(
            environment.substitute(&Type::Generic("T".into())),
            Type::I32
        );
        assert_eq!(
            environment.substitute(&Type::Reference {
                mutable: false,
                inner: Box::new(Type::Generic("T".into()))
            }),
            Type::Reference {
                mutable: false,
                inner: Box::new(Type::I32)
            }
        );
    }

    #[test]
    fn structural_type_requires_matching_fields() {
        let source = StructuralType {
            name: "Source".into(),
            fields: vec![("x".into(), Type::I32), ("y".into(), Type::I32)],
        };
        let required = StructuralType {
            name: "Required".into(),
            fields: vec![("x".into(), Type::I32)],
        };
        assert!(source.compatible_with(&required));
        assert!(!source.compatible_with(&StructuralType {
            name: "Missing".into(),
            fields: vec![("z".into(), Type::I32)]
        }));
    }
}
