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

    /// Where the grammar first stopped reading. A file its own language rejects says nothing
    /// about why, so this says where — which is the whole of what somebody can act on.
    pub fn first_error(&self) -> Option<Span> {
        let mut walk = self.tree.walk();
        stopped(&mut walk)
    }

    /// A name the grammar read as one of the language's own modifier words.
    ///
    /// Kotlin lets a value be called `open` or `sealed`, and the compiler takes it, but the
    /// grammar reads the modifier before it reads the name and everything after stops making
    /// sense. The modifier node the grammar wrongly built is the evidence, so it is what is
    /// reported rather than a guess at which line looks wrong.
    pub fn misread_modifier(&self) -> Option<(String, Span)> {
        let mut walk = self.tree.walk();
        misread(&mut walk, false, &self.source)
    }
}

/// The modifier words Kotlin also lets be names. A hard keyword — `private`, `object` — can never
/// be one, so a hard keyword read as a modifier is simply a modifier.
const SOFT: [&str; 20] = [
    "open",
    "sealed",
    "inner",
    "data",
    "value",
    "expect",
    "actual",
    "operator",
    "infix",
    "inline",
    "external",
    "suspend",
    "annotation",
    "companion",
    "const",
    "lateinit",
    "override",
    "abstract",
    "final",
    "vararg",
];

/// A modifier node sitting inside a stretch the grammar could not read.
fn misread(
    walk: &mut tree_sitter::TreeCursor<'_>,
    inside: bool,
    source: &str,
) -> Option<(String, Span)> {
    let node = walk.node();
    // Only a modifier hanging straight off the unreadable stretch is one the grammar invented: a
    // name it took for a keyword, with nothing for the keyword to modify. A modifier inside a
    // declaration — `data class` — is doing its real job. The grammar leaves the invented one
    // either bare or wrapped in a `modifiers` node of its own, so both count.
    let text = source
        .get(node.start_byte()..node.end_byte())
        .unwrap_or_default()
        .trim()
        .to_owned();
    if inside
        && (node.kind() == "modifiers" || node.kind().ends_with("_modifier"))
        && SOFT.contains(&text.as_str())
    {
        return Some((
            text,
            Span::new(
                u32::try_from(node.start_byte()).unwrap_or(u32::MAX),
                u32::try_from(node.end_byte()).unwrap_or(u32::MAX),
            ),
        ));
    }
    if !node.has_error() && !node.is_error() {
        return None;
    }
    let here = node.is_error();
    let mut found = None;
    if walk.goto_first_child() {
        loop {
            found = misread(walk, here, source);
            if found.is_some() || !walk.goto_next_sibling() {
                break;
            }
        }
        walk.goto_parent();
    }
    found
}

/// The first node the grammar could not read, found depth-first so the innermost one wins.
fn stopped(walk: &mut tree_sitter::TreeCursor<'_>) -> Option<Span> {
    let node = walk.node();
    if node.is_error() || node.is_missing() {
        return Some(Span::new(
            u32::try_from(node.start_byte()).unwrap_or(u32::MAX),
            u32::try_from(node.end_byte()).unwrap_or(u32::MAX),
        ));
    }
    if !node.has_error() {
        return None;
    }
    let mut found = None;
    if walk.goto_first_child() {
        loop {
            found = stopped(walk);
            if found.is_some() || !walk.goto_next_sibling() {
                break;
            }
        }
        walk.goto_parent();
    }
    found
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
