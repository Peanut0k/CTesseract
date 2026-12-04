use ct_diagnostics::Diagnostic;
use ct_source::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingState {
    Available,
    Moved,
}

#[derive(Debug, Clone)]
pub struct Binding {
    pub state: BindingState,
    pub mutable: bool,
    pub moved_fields: Vec<String>,
    pub immutable_borrows: u32,
    pub mutable_borrowed: bool,
    pub span: Span,
}

#[derive(Debug, Clone, Default)]
pub struct OwnershipScope {
    bindings: Vec<(String, Binding)>,
}

impl OwnershipScope {
    pub fn declare(&mut self, name: String, mutable: bool, span: Span) {
        self.bindings.push((
            name,
            Binding {
                state: BindingState::Available,
                mutable,
                moved_fields: Vec::new(),
                immutable_borrows: 0,
                mutable_borrowed: false,
                span,
            },
        ));
    }

    pub fn binding_mut(&mut self, name: &str) -> Option<&mut Binding> {
        self.bindings
            .iter_mut()
            .rev()
            .find(|(candidate, _)| candidate == name)
            .map(|(_, binding)| binding)
    }

    pub fn binding(&self, name: &str) -> Option<&Binding> {
        self.bindings
            .iter()
            .rev()
            .find(|(candidate, _)| candidate == name)
            .map(|(_, binding)| binding)
    }

    pub fn move_binding(&mut self, name: &str, use_span: Span) -> Result<(), Diagnostic> {
        let binding = self.binding_mut(name).ok_or_else(|| {
            Diagnostic::error(
                "CT4001",
                format!("use of undeclared variable '{name}'"),
                Some(use_span),
            )
        })?;
        if binding.state == BindingState::Moved {
            return Err(Diagnostic::error(
                "CT4002",
                format!("use of moved variable '{name}'"),
                Some(use_span),
            ));
        }
        binding.state = BindingState::Moved;
        Ok(())
    }

    pub fn move_field(
        &mut self,
        name: &str,
        field: &str,
        use_span: Span,
    ) -> Result<(), Diagnostic> {
        let binding = self.binding_mut(name).ok_or_else(|| {
            Diagnostic::error(
                "CT4001",
                format!("use of undeclared variable '{name}'"),
                Some(use_span),
            )
        })?;
        if binding.state == BindingState::Moved {
            return Err(Diagnostic::error(
                "CT4002",
                format!("use of moved variable '{name}'"),
                Some(use_span),
            ));
        }
        if binding.moved_fields.iter().any(|moved| moved == field) {
            return Err(Diagnostic::error(
                "CT4003",
                format!("field '{name}.{field}' was moved and cannot be reused"),
                Some(use_span),
            ));
        }
        binding.moved_fields.push(field.to_owned());
        Ok(())
    }

    pub fn use_field(
        &self,
        name: &str,
        field: &str,
        use_span: Span,
    ) -> Result<&Binding, Diagnostic> {
        let binding = self.binding(name).ok_or_else(|| {
            Diagnostic::error(
                "CT4001",
                format!("use of undeclared variable '{name}'"),
                Some(use_span),
            )
        })?;
        if binding.state == BindingState::Moved {
            return Err(Diagnostic::error(
                "CT4002",
                format!("use of moved variable '{name}'"),
                Some(use_span),
            ));
        }
        if binding.moved_fields.iter().any(|moved| moved == field) {
            return Err(Diagnostic::error(
                "CT4003",
                format!("field '{name}.{field}' was moved and cannot be reused"),
                Some(use_span),
            ));
        }
        Ok(binding)
    }

    pub fn use_binding(&self, name: &str, use_span: Span) -> Result<&Binding, Diagnostic> {
        let binding = self.binding(name).ok_or_else(|| {
            Diagnostic::error(
                "CT4001",
                format!("use of undeclared variable '{name}'"),
                Some(use_span),
            )
        })?;
        if binding.state == BindingState::Moved {
            return Err(Diagnostic::error(
                "CT4002",
                format!("use of moved variable '{name}'"),
                Some(use_span),
            ));
        }
        Ok(binding)
    }

    pub fn borrow_immutable(&mut self, name: &str, use_span: Span) -> Result<(), Diagnostic> {
        let binding = self.binding_mut(name).ok_or_else(|| {
            Diagnostic::error(
                "CT4001",
                format!("use of undeclared variable '{name}'"),
                Some(use_span),
            )
        })?;
        if binding.state == BindingState::Moved {
            return Err(Diagnostic::error(
                "CT4002",
                format!("use of moved variable '{name}'"),
                Some(use_span),
            ));
        }
        if binding.mutable_borrowed {
            return Err(Diagnostic::error(
                "CT4004",
                format!("cannot immutably borrow '{name}' while it is mutably borrowed"),
                Some(use_span),
            ));
        }
        binding.immutable_borrows = binding.immutable_borrows.saturating_add(1);
        Ok(())
    }

    pub fn borrow_mutable(&mut self, name: &str, use_span: Span) -> Result<(), Diagnostic> {
        let binding = self.binding_mut(name).ok_or_else(|| {
            Diagnostic::error(
                "CT4001",
                format!("use of undeclared variable '{name}'"),
                Some(use_span),
            )
        })?;
        if binding.state == BindingState::Moved {
            return Err(Diagnostic::error(
                "CT4002",
                format!("use of moved variable '{name}'"),
                Some(use_span),
            ));
        }
        if binding.mutable_borrowed || binding.immutable_borrows != 0 {
            return Err(Diagnostic::error(
                "CT4005",
                format!("cannot mutably borrow '{name}' while it is borrowed"),
                Some(use_span),
            ));
        }
        if !binding.mutable {
            return Err(Diagnostic::error(
                "CT4006",
                format!("cannot mutably borrow immutable variable '{name}'"),
                Some(use_span),
            ));
        }
        binding.mutable_borrowed = true;
        Ok(())
    }

    pub fn inherit(&self) -> Self {
        Self {
            bindings: self.bindings.clone(),
        }
    }

    pub fn bindings(&self) -> &[(String, Binding)] {
        &self.bindings
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ct_source::FileId;

    #[test]
    fn tracks_moves_and_prevents_reuse() {
        let mut scope = OwnershipScope::default();
        let span = Span::empty(FileId(0), 0);
        scope.declare("value".into(), false, span);
        assert!(scope.move_binding("value", span).is_ok());
        assert!(scope.move_binding("value", span).is_err());
    }
    #[test]
    fn tracks_partial_field_moves() {
        let mut scope = OwnershipScope::default();
        let span = Span::empty(FileId(0), 0);
        scope.declare("value".into(), false, span);
        assert!(scope.move_field("value", "x", span).is_ok());
        assert!(scope.move_field("value", "x", span).is_err());
        assert!(scope.use_field("value", "y", span).is_ok());
    }
    #[test]
    fn rejects_conflicting_borrows() {
        let mut scope = OwnershipScope::default();
        let span = Span::empty(FileId(0), 0);
        scope.declare("value".into(), true, span);
        assert!(scope.borrow_mutable("value", span).is_ok());
        assert!(scope.borrow_immutable("value", span).is_err());
    }
}
