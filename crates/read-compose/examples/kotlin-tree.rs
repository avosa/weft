//! Print the grammar shape of a Kotlin snippet, to check a reader against the real tree.

fn main() {
    let path = std::env::args().nth(1).expect("a file to read");
    let source = std::fs::read_to_string(&path).expect("the file reads");
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_kotlin_ng::LANGUAGE.into())
        .expect("the grammar loads");
    let tree = parser.parse(&source, None).expect("the file parses");
    walk(&mut tree.walk(), &source, 0);
}

fn walk(cursor: &mut tree_sitter::TreeCursor<'_>, source: &str, depth: usize) {
    let node = cursor.node();
    let text = &source[node.byte_range()];
    let one = text.lines().next().unwrap_or_default();
    println!(
        "{:indent$}{} :: {}",
        "",
        node.kind(),
        one,
        indent = depth * 2
    );
    if cursor.goto_first_child() {
        loop {
            walk(cursor, source, depth + 1);
            if !cursor.goto_next_sibling() {
                break;
            }
        }
        cursor.goto_parent();
    }
}
