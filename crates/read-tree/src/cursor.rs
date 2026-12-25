//! Walking a tree-sitter tree without repeating the same five lines in two readers.

use diag::Span;
use tree_sitter::{Node as TsNode, Tree};

/// One node, with the source it came from, so reading its text is one call.
#[derive(Clone, Copy)]
pub struct Node<'a> {
    node: TsNode<'a>,
    source: &'a str,
}

impl<'a> Node<'a> {
    /// A node over `source`.
    pub fn new(node: TsNode<'a>, source: &'a str) -> Self {
        Self { node, source }
    }

    /// The grammar's name for this node, such as `call_expression`.
    pub fn kind(&self) -> &'a str {
        self.node.kind()
    }

    /// The text this node covers.
    pub fn text(&self) -> &'a str {
        self.node
            .utf8_text(self.source.as_bytes())
            .unwrap_or_default()
    }

    /// The text as a name, with the quoting a language uses for a name that is also one of its
    /// own words removed. Kotlin and Swift both write such a name in backticks, and a prop called
    /// `when` is read back as `when`, not as `` `when` ``.
    pub fn name(&self) -> &'a str {
        self.text().trim_matches('`')
    }

    /// Where it is, as a Weft span.
    pub fn span(&self) -> Span {
        Span::new(
            u32::try_from(self.node.start_byte()).unwrap_or(0),
            u32::try_from(self.node.end_byte()).unwrap_or(0),
        )
    }

    /// Whether the grammar could not read this node or anything inside it.
    pub fn has_error(&self) -> bool {
        self.node.has_error()
    }

    /// Every named child, in order.
    pub fn children(&self) -> Vec<Node<'a>> {
        let mut cursor = self.node.walk();
        let children: Vec<TsNode<'a>> = self.node.named_children(&mut cursor).collect();
        children
            .into_iter()
            .map(|child| Node::new(child, self.source))
            .collect()
    }

    /// The child the grammar gave this field name.
    pub fn field(&self, name: &str) -> Option<Node<'a>> {
        self.node
            .child_by_field_name(name)
            .map(|child| Node::new(child, self.source))
    }

    /// The first named child of this kind, however deep it is.
    pub fn find(&self, kind: &str) -> Option<Node<'a>> {
        if self.kind() == kind {
            return Some(*self);
        }
        self.children()
            .into_iter()
            .find_map(|child| child.find(kind))
    }

    /// The first node of this kind below here, not counting this node itself.
    ///
    /// `find` answers with the node it is asked on when the kind matches, which is right for
    /// "is there one of these here" and wrong for "what is inside this one".
    pub fn inner(&self, kind: &str) -> Option<Node<'a>> {
        self.children()
            .into_iter()
            .find_map(|child| child.find(kind))
    }

    /// Every named child of this kind, however deep, in order.
    pub fn find_all(&self, kind: &str) -> Vec<Node<'a>> {
        let mut found = Vec::new();
        self.collect(kind, &mut found);
        found
    }

    fn collect(&self, kind: &str, found: &mut Vec<Node<'a>>) {
        if self.kind() == kind {
            found.push(*self);
        }
        for child in self.children() {
            child.collect(kind, found);
        }
    }

    /// Every named child of this kind that is a direct child.
    pub fn children_of(&self, kind: &str) -> Vec<Node<'a>> {
        self.children()
            .into_iter()
            .filter(|child| child.kind() == kind)
            .collect()
    }

    /// The first direct child of this kind.
    pub fn child_of(&self, kind: &str) -> Option<Node<'a>> {
        self.children()
            .into_iter()
            .find(|child| child.kind() == kind)
    }
}

impl std::fmt::Debug for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}({:?})", self.kind(), self.text())
    }
}

/// A parsed file, kept alongside its source so every node can read its own text.
pub struct Cursor {
    tree: Tree,
    source: String,
}

impl Cursor {
    /// A cursor over a parsed tree.
    pub fn new(tree: Tree, source: impl Into<String>) -> Self {
        Self {
            tree,
            source: source.into(),
        }
    }

    /// The whole file.
    pub fn root(&self) -> Node<'_> {
        Node::new(self.tree.root_node(), &self.source)
    }

    /// The source the tree was parsed from.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Whether the grammar could not read the file.
    pub fn has_error(&self) -> bool {
        self.tree.root_node().has_error()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny grammar-free check: tree-sitter with no language set parses nothing, so the cursor
    /// is exercised through the readers' own tests. This one proves the span arithmetic.
    #[test]
    fn a_span_covers_the_bytes_a_node_holds() {
        let span = Span::new(3, 9);
        assert_eq!(span.len(), 6);
        assert_eq!(span.range(), 3..9);
    }
}
