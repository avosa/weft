//! Reading a Swift type annotation into the IR's type system.

use ir::Type;
use read_tree::Node;

/// The type a Swift annotation names, or the reason it cannot be one.
pub fn read(node: Node<'_>) -> Result<Type, String> {
    match node.kind() {
        "type_annotation" => node
            .children()
            .into_iter()
            .find(|child| child.kind() != "simple_identifier")
            .map_or_else(|| Err("an annotation with no type".to_owned()), read),
        "user_type" => user(node),
        "optional_type" => node.children().first().copied().map_or_else(
            || Err("an optional with nothing in it".to_owned()),
            |inner| read(inner).map(Type::optional),
        ),
        "array_type" => node.children().first().copied().map_or_else(
            || Err("a list with no element type".to_owned()),
            |inner| read(inner).map(Type::list),
        ),
        "function_type" => function(node),
        // A closure's parameter list wraps each type in an item. Swift lets that item carry a
        // name — `(_ purgeLocal: Bool) -> Void` — which is kept on the event's parameter, so only
        // the type is read here.
        "tuple_type_item" => node
            .children()
            .into_iter()
            .find(|child| !matches!(child.kind(), "simple_identifier" | "wildcard_pattern"))
            .map_or_else(|| Err("a parameter with no type".to_owned()), read),
        "tuple_type" => Err("a tuple, which no other platform has".to_owned()),
        "dictionary_type" => {
            Err("a dictionary; pass what it holds as a list of a model type".to_owned())
        }
        _ => Err(format!(
            "a `{}`, which Weft cannot write in Kotlin and Vue",
            node.kind()
        )),
    }
}

/// What a refusal says when a property is declared as a set of tokens. The caller reads it off the
/// front and raises the diagnostic that names the fix, rather than every type refusal reading the
/// same.
pub(crate) const TOKEN_SET: &str = "a set of tokens rather than a type: ";

/// A named type, which is either one Weft knows or a model the app provides.
fn user(node: Node<'_>) -> Result<Type, String> {
    let name = node
        .find("type_identifier")
        .map(|identifier| identifier.text().to_owned())
        .unwrap_or_default();
    Ok(match name.as_str() {
        "String" => Type::Text,
        "Int" => Type::Int,
        "Double" | "Float" | "CGFloat" => Type::Number,
        "Bool" => Type::Bool,
        "Color" => Type::Token {
            kind: ir::TokenKind::Color,
        },
        "WeftTextStyle" => Type::Token {
            kind: ir::TokenKind::Typography,
        },
        // Every other kind is a measurement or a fill underneath, so each is declared under a
        // name of its own rather than the `CGFloat` they share. Reading the bare type back would
        // turn a `Length` prop into a plain number.
        "WeftLength" => Type::Token {
            kind: ir::TokenKind::Dimension,
        },
        "WeftCorner" => Type::Token {
            kind: ir::TokenKind::Radius,
        },
        "WeftSeconds" => Type::Token {
            kind: ir::TokenKind::Duration,
        },
        "WeftFill" => Type::Token {
            kind: ir::TokenKind::Gradient,
        },
        // `Array<T>` and `[T]` are the same list; the brackets are an `array_type`.
        "Array" => {
            let inner = node
                .find("type_arguments")
                .and_then(|arguments| arguments.children().first().copied())
                .ok_or_else(|| "a list with no element type".to_owned())?;
            Type::list(read(inner)?)
        }
        "Optional" => {
            let inner = node
                .find("type_arguments")
                .and_then(|arguments| arguments.children().first().copied())
                .ok_or_else(|| "an optional with nothing in it".to_owned())?;
            Type::optional(read(inner)?)
        }
        // A token set read as a type becomes a model the application is expected to provide, and
        // the generated source then names a type nobody wrote on any platform. The sets Weft owns
        // are known here, so saying so is better than passing one through.
        other if other.starts_with("Weft") => {
            return Err(format!("{TOKEN_SET}`{other}`"));
        }
        // Anything else is a model the app owns, passed through untouched.
        other => Type::Model {
            name: other.to_owned(),
            module: String::new(),
        },
    })
}

/// A closure type, which becomes a callback.
fn function(node: Node<'_>) -> Result<Type, String> {
    let mut params = Vec::new();
    if let Some(tuple) = node.child_of("tuple_type") {
        for child in tuple.children() {
            // An empty tuple is a closure with no arguments, which has no children to read.
            params.push(read(child)?);
        }
    }
    Ok(Type::Callback { params })
}

/// The names a closure gives its parameters, in order, with `None` where one is unnamed.
///
/// Swift writes `_ purgeLocal` so a caller reads what the value is; Weft keeps the name so every
/// platform calls it the same thing.
pub fn names(node: Node<'_>) -> Vec<Option<String>> {
    // The annotation wraps the closure, so the parameter list is found from whichever of the two
    // the caller holds.
    node.child_of("function_type")
        .unwrap_or(node)
        .child_of("tuple_type")
        .map(|tuple| {
            tuple
                .children()
                .into_iter()
                .map(|item| {
                    item.children()
                        .into_iter()
                        .rfind(|child| child.kind() == "simple_identifier")
                        .map(|identifier| identifier.text().to_owned())
                        .filter(|name| name != "_")
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    /// Read the type of the one property a snippet declares.
    fn type_of(annotation: &str) -> Result<Type, String> {
        let source = format!("struct S: WeftComponent {{\n  let value: {annotation}\n}}\n");
        let cursor = parse(&source).expect("the grammar rejected the snippet");
        let property = cursor
            .root()
            .find("property_declaration")
            .expect("no property");
        let annotation = property.find("type_annotation").expect("no annotation");
        read(annotation)
    }

    #[test]
    fn reads_the_types_every_platform_has() {
        assert_eq!(type_of("String"), Ok(Type::Text));
        assert_eq!(type_of("Int"), Ok(Type::Int));
        assert_eq!(type_of("Double"), Ok(Type::Number));
        assert_eq!(type_of("Bool"), Ok(Type::Bool));
    }

    #[test]
    fn reads_a_list_written_either_way() {
        assert_eq!(type_of("[String]"), Ok(Type::list(Type::Text)));
        assert_eq!(type_of("Array<Int>"), Ok(Type::list(Type::Int)));
    }

    #[test]
    fn reads_an_optional_written_either_way() {
        assert_eq!(type_of("String?"), Ok(Type::optional(Type::Text)));
        assert_eq!(type_of("Optional<Bool>"), Ok(Type::optional(Type::Bool)));
    }

    #[test]
    fn a_model_passes_through_untouched() {
        assert_eq!(
            type_of("Post"),
            Ok(Type::Model {
                name: "Post".to_owned(),
                module: String::new()
            })
        );
    }

    #[test]
    fn a_closure_becomes_a_callback() {
        assert_eq!(
            type_of("() -> Void"),
            Ok(Type::Callback { params: Vec::new() })
        );
        assert_eq!(
            type_of("(String) -> Void"),
            Ok(Type::Callback {
                params: vec![Type::Text]
            })
        );
    }

    #[test]
    fn a_type_no_other_platform_has_is_refused_by_name() {
        assert!(type_of("(Int, Int)").is_err());
        assert!(type_of("[String: Int]").is_err());
    }
}
