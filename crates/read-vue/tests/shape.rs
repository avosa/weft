//! Finding one thing in a node tree, shared by the reader tests.

use ir::{Binding, Expr, Node};

/// The first loop anywhere in a tree.
pub fn each(node: &Node) -> Option<&Node> {
    match node {
        Node::Each { .. } => Some(node),
        Node::Element { element } => element.children.iter().find_map(each),
        Node::Fragment { children, .. } => children.iter().find_map(each),
        Node::Conditional {
            branches, fallback, ..
        } => branches
            .iter()
            .find_map(|branch| each(&branch.body))
            .or_else(|| fallback.as_deref().and_then(each)),
        Node::Adaptive { arms, .. } => arms.entries().find_map(|(_, arm)| each(arm)),
        Node::Text { .. } => None,
    }
}

/// Where a reference's first name comes from.
pub fn binding(expr: &Expr) -> Option<Binding> {
    match expr {
        Expr::Ref { binding, .. } => Some(*binding),
        _ => None,
    }
}
