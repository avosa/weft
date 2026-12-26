//! Reading a Kotlin type into the IR's type system.

use ir::Type;
use read_tree::Node;

/// The type a Kotlin annotation names, or the reason it cannot be one.
pub fn read(node: Node<'_>) -> Result<Type, String> {
    match node.kind() {
        "user_type" => user(node),
        "nullable_type" => node.children().first().copied().map_or_else(
            || Err("a nullable with nothing in it".to_owned()),
            |inner| read(inner).map(Type::optional),
        ),
        "function_type" => function(node),
        // A generic's argument is wrapped in a projection, which carries nothing else.
        "type_projection" => node
            .children()
            .first()
            .copied()
            .map_or_else(|| Err("a type argument with no type".to_owned()), read),
        // Kotlin lets a lambda name its parameters for the reader's sake: `(purgeLocal: Boolean)
        // -> Unit`. The name is carried on the event's parameter, so here only the type is read.
        "parameter" => node
            .children()
            .into_iter()
            .find(|child| child.kind() != "identifier")
            .map_or_else(|| Err("a lambda parameter with no type".to_owned()), read),
        "parenthesized_type" => node
            .children()
            .first()
            .copied()
            .map_or_else(|| Err("brackets with no type in them".to_owned()), read),
        _ => Err(format!(
            "a `{}`, which Weft cannot write in Swift and Vue",
            node.kind()
        )),
    }
}

/// A named type, which is either one Weft knows or a model the app provides.
fn user(node: Node<'_>) -> Result<Type, String> {
    let name = node
        .child_of("identifier")
        .map(|identifier| identifier.text().to_owned())
        .unwrap_or_default();
    Ok(match name.as_str() {
        "String" => Type::Text,
        "Int" | "Long" => Type::Int,
        "Double" | "Float" => Type::Number,
        "Boolean" => Type::Bool,
        "Color" => Type::Token {
            kind: ir::TokenKind::Color,
        },
        "TextStyle" => Type::Token {
            kind: ir::TokenKind::Typography,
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
        "Dp" => Type::Token {
            kind: ir::TokenKind::Dimension,
        },
        "List" | "Array" => {
            let inner = argument(node).ok_or_else(|| "a list with no element type".to_owned())?;
            Type::list(read(inner)?)
        }
        "Map" => Err("a map; pass what it holds as a list of a model type".to_owned())?,
        other => Type::Model {
            name: other.to_owned(),
            module: String::new(),
        },
    })
}

/// The one type argument a generic carries.
fn argument(node: Node<'_>) -> Option<Node<'_>> {
    node.find("type_arguments")
        .and_then(|arguments| arguments.children().first().copied())
        .or_else(|| {
            node.children()
                .into_iter()
                .find(|child| child.kind() == "user_type")
        })
}

/// A lambda type, which becomes a callback.
fn function(node: Node<'_>) -> Result<Type, String> {
    let mut params = Vec::new();
    if let Some(parameters) = node.child_of("function_type_parameters") {
        for child in parameters.children() {
            params.push(read(child)?);
        }
    }
    Ok(Type::Callback { params })
}

/// The names a lambda gives its parameters, in order, with `None` where one is unnamed.
///
/// Kotlin writes a name for the reader's sake; Weft keeps it so what a caller handles is called
/// what the author called it, on every platform.
pub fn names(node: Node<'_>) -> Vec<Option<String>> {
    node.child_of("function_type_parameters")
        .map(|parameters| {
            parameters
                .children()
                .into_iter()
                .map(|child| {
                    (child.kind() == "parameter")
                        .then(|| child.child_of("identifier").map(|it| it.text().to_owned()))
                        .flatten()
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    /// Read the type of the one parameter a snippet declares.
    fn type_of(annotation: &str) -> Result<Type, String> {
        let source = format!("@Composable\nfun S(value: {annotation}) {{\n    Text(\"x\")\n}}\n");
        let cursor = parse(&source).expect("the grammar rejected the snippet");
        let parameter = cursor.root().find("parameter").expect("no parameter");
        let ty = parameter
            .children()
            .into_iter()
            .find(|child| child.kind() != "identifier")
            .expect("no type");
        read(ty)
    }

    #[test]
    fn reads_the_types_every_platform_has() {
        assert_eq!(type_of("String"), Ok(Type::Text));
        assert_eq!(type_of("Int"), Ok(Type::Int));
        assert_eq!(type_of("Double"), Ok(Type::Number));
        assert_eq!(type_of("Boolean"), Ok(Type::Bool));
    }

    #[test]
    fn reads_a_list_and_a_nullable() {
        assert_eq!(type_of("List<String>"), Ok(Type::list(Type::Text)));
        assert_eq!(type_of("String?"), Ok(Type::optional(Type::Text)));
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
    fn a_lambda_becomes_a_callback() {
        assert_eq!(
            type_of("() -> Unit"),
            Ok(Type::Callback { params: Vec::new() })
        );
        assert_eq!(
            type_of("(String) -> Unit"),
            Ok(Type::Callback {
                params: vec![Type::Text]
            })
        );
    }

    #[test]
    fn a_type_no_other_platform_has_is_refused_by_name() {
        assert!(type_of("Map<String, Int>").is_err());
    }
}
