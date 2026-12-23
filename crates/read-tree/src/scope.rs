//! The names a component declares, which both readers resolve against.

use std::collections::BTreeMap;

use ir::Binding;

/// One declared name and where it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declared {
    /// Where the name comes from.
    pub binding: Binding,
}

/// Every name a component declares, in one place, because they share one namespace.
#[derive(Clone, Debug, Default)]
pub struct Scope {
    names: BTreeMap<String, Declared>,
}

impl Scope {
    /// An empty scope.
    pub fn new() -> Self {
        Self::default()
    }

    /// Declare a name.
    pub fn bind(&mut self, name: impl Into<String>, binding: Binding) {
        self.names.insert(name.into(), Declared { binding });
    }

    /// Where a name comes from, when it is declared.
    pub fn binding(&self, name: &str) -> Option<Binding> {
        self.names.get(name).map(|declared| declared.binding)
    }

    /// Whether a name is declared.
    pub fn has(&self, name: &str) -> bool {
        self.names.contains_key(name)
    }

    /// Every declared name, in order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.names.keys().map(String::as_str)
    }

    /// How many names are declared.
    pub fn len(&self) -> usize {
        self.names.len()
    }

    /// Whether nothing is declared.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_name_shares_one_namespace() {
        let mut scope = Scope::new();
        scope.bind("post", Binding::Prop);
        scope.bind("expanded", Binding::State);
        scope.bind("label", Binding::Computed);
        assert_eq!(scope.len(), 3);
        assert_eq!(scope.binding("post"), Some(Binding::Prop));
        assert_eq!(scope.binding("expanded"), Some(Binding::State));
        assert!(scope.has("label"));
        assert_eq!(scope.binding("missing"), None);
        assert_eq!(
            scope.names().collect::<Vec<_>>(),
            vec!["expanded", "label", "post"]
        );
    }

    #[test]
    fn a_second_declaration_replaces_the_first() {
        let mut scope = Scope::new();
        scope.bind("x", Binding::Prop);
        scope.bind("x", Binding::State);
        assert_eq!(scope.binding("x"), Some(Binding::State));
        assert_eq!(scope.len(), 1);
    }
}
