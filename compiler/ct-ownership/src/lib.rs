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
}
