//! The Compose reader: a strict subset of composable functions, into the Weft IR.
//!
//! A `*.ui.kt` component is a `@Composable fun`: its parameters are the props, its lambda
//! parameters are the events, its `remember { mutableStateOf(…) }` is the local state, and its
//! body is the view tree. Anything outside the subset is a diagnostic that names the
//! alternative.
//!
//! The reader needs syntax, not type information, which is what makes a grammar enough and keeps
//! it independent of any Kotlin toolchain.

mod expr;
mod ty;
mod view;

use std::path::Path;

use diag::{Code, Diagnostic, Report, SourceFile, Span};
use ir::{Binding, Component, Event, Expr, Language, Param, Prop, State, Type};
use read_tree::{Cursor, Node, Scope};
use tree_sitter::Parser;

/// Parse Kotlin, or report that its own grammar rejected it.
pub fn parse(source: &str) -> Option<Cursor> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_kotlin_ng::LANGUAGE.into())
        .ok()?;
    let tree = parser.parse(source, None)?;
    Some(Cursor::new(tree, source))
}

/// Read one component. Returns `None` when something stopped the read; the report says what.
pub fn read(path: &Path, text: &str, report: &mut Report) -> Option<Component> {
    report.add_source(SourceFile::new(path, text));

    let Some(cursor) = parse(text) else {
        report.push(read_tree::syntax_error(path, Span::ZERO, "Kotlin file"));
        return None;
    };
    if cursor.has_error() {
        // A node the grammar could not read, or one it expected and never found: both are
        // places somebody can go and look, and only the first of them is worth saying.
        let span = cursor.first_error().unwrap_or(Span::ZERO);
        report.push(
            misread_modifier(path, &cursor)
                .unwrap_or_else(|| read_tree::syntax_error(path, span, "Kotlin file")),
        );
        return None;
    }

    let root = cursor.root();
    let Some(declaration) = composable(root) else {
        report.push(
            Diagnostic::error(Code::NotAComponent)
                .message("this file declares no Weft component")
                .at(path, root.span(), "here")
                .help("a component is a `@Composable fun` whose name matches its file"),
        );
        return None;
    };

    let name = declaration
        .child_of("identifier")
        .map(|identifier| identifier.text().to_owned())
        .unwrap_or_default();
    let expected = component_name(path);
    if !expected.is_empty() && name != expected {
        report.push(
            Diagnostic::error(Code::ComponentNameMismatch)
                .message(format!(
                    "`{name}` is declared in a file called `{expected}`"
                ))
                .at(path, declaration.span(), "declared here")
                .help(format!(
                    "rename the function to `{expected}`, or rename the file"
                )),
        );
        return None;
    }

    let mut signature = Signature::default();
    read_parameters(path, root, declaration, &mut signature, report);

    let Some(body) = declaration
        .child_of("function_body")
        .and_then(|body| body.child_of("block"))
    else {
        report.push(
            Diagnostic::error(Code::MissingTemplate)
                .message("this composable has no body")
                .at(path, declaration.span(), "declared here")
                .help("a component's body holds at least one view"),
        );
        return None;
    };

    read_state(path, body, &mut signature, report);

    let reader = view::View {
        path,
        scope: &signature.scope,
        slots: &signature.slots,
        within: None,
    };
    let tree = match reader.block(body) {
        Ok(tree) => tree,
        Err(problem) => {
            report.push(problem);
            return None;
        }
    };

    let mut component = Component {
        name,
        language: Language::known(Language::COMPOSE),
        source: path.to_path_buf(),
        doc: doc_above(root, declaration),
        imports: model_imports(root),
        props: signature.props,
        events: signature.events,
        state: signature.state,
        computed: signature.computed,
        body: tree,
        fixed_layout: signature.fixed_layout,
    };
    // Each language says the same element's attributes in its own order. One order here is what
    // makes the same component read as the same IR whichever language it was written in.
    component.body.canonical();
    Some(component)
}

/// Every model the file brings in from the app, as the types the other two targets have to
/// import by name.
///
/// `import Core.LiveGift` names one model and the module it comes from. Nothing read them, so a
/// component authored in Kotlin came back having never heard of the app's own types and the
/// other two targets were written without the import they need.
fn model_imports(root: Node<'_>) -> Vec<ir::Import> {
    let mut out = Vec::new();
    for node in root.find_all("import") {
        let text = node.text();
        let Some(path) = text.split_whitespace().nth(1) else {
            continue;
        };
        // The toolkit a platform arranges with is Weft's to write, per target: carried across, an
        // `androidx.compose` import landed at the top of a Swift file that could never compile.
        // What a component does need carried is the application's own model types.
        if PLATFORM_MODULES
            .iter()
            .any(|module| path.trim().starts_with(module))
        {
            continue;
        }
        if let Some((module, name)) = path.trim().rsplit_once('.')
            && name.starts_with(|first: char| first.is_uppercase())
        {
            out.push(ir::Import {
                name: name.to_owned(),
                module: module.to_owned(),
            });
        }
    }
    out
}

/// Namespaces that belong to the platform rather than to the application. Every target writes its
/// own arrangement toolkit, so an import from one of these says nothing a component carries.
const PLATFORM_MODULES: [&str; 6] = [
    "androidx.",
    "android.",
    "kotlin.",
    "kotlinx.",
    "java.",
    "javax.",
];

/// A component's name is its file name without the extension.
pub fn component_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        // Everything from the first dot is extension: `Card.ui.swift` and an application's own
        // `Card.swift` both name a component called `Card`.
        .map(|name| name.split('.').next().unwrap_or(name).to_owned())
        .unwrap_or_default()
}

/// Every enum class of plain cases the file declares, by name.
fn enums_in(root: Node<'_>) -> Vec<(String, Vec<String>)> {
    let mut found = Vec::new();
    for declaration in root.children_of("class_declaration") {
        let Some(enumeration) = declaration.child_of("enum_class_body") else {
            continue;
        };
        let Some(name) = declaration
            .child_of("identifier")
            .map(|node| node.text().to_owned())
        else {
            continue;
        };
        let cases: Vec<String> = enumeration
            .children_of("enum_entry")
            .into_iter()
            .filter_map(|entry| {
                entry
                    .child_of("identifier")
                    .map(|node| node.text().to_owned())
            })
            .collect();
        if !cases.is_empty() {
            found.push((name, cases));
        }
    }
    found
}

/// A model type that names one of the file's own enums is that set of cases.
///
/// Kotlin spells a case in upper camel and Weft keeps the name the way a template writes it, so
/// the cases are lowered the way every other keyword is.
fn named_enum(ty: Type, enums: &[(String, Vec<String>)]) -> Type {
    match ty {
        Type::Model { ref name, .. } => match enums.iter().find(|(known, _)| known == name) {
            Some((_, cases)) => Type::Enum {
                cases: cases.iter().map(|case| lower_first(case)).collect(),
            },
            None => ty,
        },
        Type::List { of } => Type::list(named_enum(*of, enums)),
        Type::Optional { of } => Type::optional(named_enum(*of, enums)),
        other => other,
    }
}

/// `small` from `Small`, leaving the rest of the name alone.
fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => name.to_owned(),
    }
}

/// The documentation written immediately above `node`, when there is any.
///
/// A doc comment is a sibling of what it documents, so this reads backwards from the declaration
/// and stops at the first thing that is not a comment.
fn doc_above(root: Node<'_>, node: Node<'_>) -> Option<String> {
    let children = root.children();
    let at = children
        .iter()
        .position(|child| child.span() == node.span())?;
    let mut lines: Vec<String> = Vec::new();
    for child in children[..at].iter().rev() {
        if !matches!(child.kind(), "comment" | "line_comment" | "block_comment") {
            break;
        }
        lines.push(child.text().to_owned());
    }
    lines.reverse();
    diag::doc_text(&lines.join("\n"))
}

/// The function a file declares as a Weft component.
fn composable(root: Node<'_>) -> Option<Node<'_>> {
    root.find_all("function_declaration")
        .into_iter()
        .find(|declaration| {
            declaration
            .child_of("modifiers")
            .is_some_and(|modifiers| modifiers.text().contains("@Composable"))
            // A preview is a composable too, and it is not the component.
            && !declaration
                .child_of("modifiers")
                .is_some_and(|modifiers| modifiers.text().contains("@Preview"))
        })
}

/// Everything a component declares.
#[derive(Default)]
struct Signature {
    props: Vec<Prop>,
    events: Vec<Event>,
    state: Vec<State>,
    computed: Vec<ir::Computed>,
    scope: Scope,
    fixed_layout: bool,
    /// The slots this composable draws by name, in the order it declares them.
    slots: Vec<String>,
}

/// Read every parameter, as the prop or event it stands for.
fn read_parameters(
    path: &Path,
    root: Node<'_>,
    declaration: Node<'_>,
    signature: &mut Signature,
    report: &mut Report,
) {
    let Some(parameters) = declaration.child_of("function_value_parameters") else {
        return;
    };
    // An `enum class Size` beside the composable is how Kotlin names a prop's fixed set, and Weft
    // keeps the cases so every target can check them.
    let enums = enums_in(root);
    // Kotlin writes a default beside its parameter rather than inside it, so a node that is not
    // itself a parameter belongs to the parameter before it.
    let mut pairs: Vec<(Node<'_>, Option<Node<'_>>)> = Vec::new();
    for child in parameters.children() {
        if child.kind() == "parameter" {
            pairs.push((child, None));
        } else if let Some(last) = pairs.last_mut() {
            last.1 = Some(child);
        }
    }
    for (parameter, given) in pairs {
        let name = parameter
            .child_of("identifier")
            .map(|identifier| identifier.name().to_owned())
            .unwrap_or_default();
        // `modifier` and `content` are what a composable takes to be positioned and to draw a
        // caller's children. The body says whether there is a slot; neither is a prop.
        if name.is_empty() || name == "modifier" || name == "content" {
            continue;
        }
        // A parameter whose type is a composable block is a slot, not a prop and not an event:
        // the caller puts views in it, and the body draws them by calling it.
        if parameter.text().contains("@Composable") {
            signature.slots.push(name.clone());
            continue;
        }
        let span = parameter.span();
        if signature.scope.has(&name) {
            report.push(
                Diagnostic::error(Code::DuplicateDeclaration)
                    .message(format!("`{name}` is declared twice"))
                    .at(path, span, "and again here")
                    .help("props, events, state and computed values share one namespace"),
            );
            continue;
        }
        let Some(annotation) = parameter
            .children()
            .into_iter()
            .find(|child| child.kind() != "identifier")
        else {
            report.push(
                Diagnostic::error(Code::PropTypeUnsupported)
                    .message(format!("`{name}` has no type"))
                    .at(path, span, "here")
                    .help("every parameter is typed, so the generated Swift and Vue agree"),
            );
            continue;
        };

        match ty::read(annotation).map(|ty| named_enum(ty, &enums)) {
            Ok(Type::Callback { params }) => {
                signature.scope.bind(&name, Binding::Prop);
                let named = ty::names(annotation);
                signature.events.push(Event {
                    name: event_of(&name),
                    params: params
                        .into_iter()
                        .enumerate()
                        .map(|(i, ty)| Param {
                            name: named
                                .get(i)
                                .cloned()
                                .flatten()
                                .unwrap_or_else(|| format!("value{i}")),
                            ty,
                        })
                        .collect(),
                    span,
                });
            }
            Ok(ty) => {
                // `compact: Boolean = false` is a parameter a caller may leave out, and the value
                // it is left out for travels with it to every platform.
                let default = given.and_then(|node| literal(node, span));
                signature.scope.bind(&name, Binding::Prop);
                signature.props.push(Prop {
                    name,
                    ty,
                    default,
                    doc: None,
                    span,
                });
            }
            Err(message) => report.push(
                Diagnostic::error(Code::PropTypeUnsupported)
                    .message(format!("`{name}` is {message}"))
                    .at(path, span, "here")
                    .help(
                        "a prop is text, a number, a boolean, an imported model, a list of those, \
                         or a lambda for a callback",
                    ),
            ),
        }
    }
}

/// What a `remember { … }` holds, or the node itself when it is not one.
fn remembered(node: Node<'_>) -> Node<'_> {
    let is_remember = node
        .children()
        .into_iter()
        .next()
        .is_some_and(|child| child.text().trim() == "remember");
    if !is_remember {
        return node;
    }
    node.child_of("annotated_lambda")
        .and_then(|annotated| annotated.child_of("lambda_literal"))
        .and_then(|lambda| {
            lambda
                .children()
                .into_iter()
                .find(|child| !matches!(child.kind(), "{" | "}" | "lambda_parameters"))
        })
        .unwrap_or(node)
}

/// Read every `remember { mutableStateOf(…) }` in the body as local state.
fn read_state(path: &Path, body: Node<'_>, signature: &mut Signature, report: &mut Report) {
    for property in body.children_of("property_declaration") {
        let name = property
            .child_of("variable_declaration")
            .map(|declaration| declaration.text().to_owned())
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let span = property.span();
        if name == "weftFixedLayout" {
            signature.fixed_layout = property.text().contains("true");
            continue;
        }
        if signature.scope.has(&name) {
            report.push(
                Diagnostic::error(Code::DuplicateDeclaration)
                    .message(format!("`{name}` is declared twice"))
                    .at(path, span, "and again here")
                    .help("props, events, state and computed values share one namespace"),
            );
            continue;
        }

        let text = property.text();
        // A loop is what a value starts as when it is to keep turning: `weftLoop(WeftDuration
        // .settle)` is a number going from nothing to one over that time, again and again.
        if ["weftLoop(", "weftSway(", "weftOnce("]
            .iter()
            .any(|name| text.contains(name))
        {
            read_turning(path, property, &name, span, signature, report);
            continue;
        }
        if text.contains("mutableStateOf") {
            let initial = property
                .find_all("value_argument")
                .into_iter()
                .find_map(|argument| literal(argument, span));
            let Some(initial) = initial else {
                report.push(
                    Diagnostic::error(Code::StateTypeUnsupported)
                        .message(format!("`{name}` has no starting value"))
                        .at(path, span, "here")
                        .help("write `var expanded by remember { mutableStateOf(false) }`"),
                );
                continue;
            };
            let ty = match &initial {
                Expr::Int { .. } => Type::Int,
                Expr::Number { .. } => Type::Number,
                Expr::Text { .. } => Type::Text,
                // Nothing says nothing about what the value will hold, so the type written on the
                // call is what says it: `mutableStateOf<Boolean?>(null)`.
                Expr::Nothing { .. } => match held(property) {
                    Ok(ty) => ty,
                    Err(message) => {
                        report.push(
                            Diagnostic::error(Code::StateTypeUnsupported)
                                .message(format!("`{name}` starts empty and is {message}"))
                                .at(path, span, "here")
                                .help(
                                    "write the type on the call, as in \
                                     `mutableStateOf<Boolean?>(null)`",
                                ),
                        );
                        continue;
                    }
                },
                _ => Type::Bool,
            };
            signature.scope.bind(&name, Binding::State);
            signature.state.push(State {
                name,
                ty,
                initial,
                span,
            });
            continue;
        }

        // A plain `val` is a derived value. Compose keeps one across recompositions with
        // `remember { … }`, which is how Weft writes it, so the expression is inside the lambda.
        let expr = property
            .children()
            .into_iter()
            .next_back()
            .map(remembered)
            .map(|node| expr::read(node, &signature.scope, path));
        match expr {
            Some(Ok(expr)) => {
                signature.scope.bind(&name, Binding::Computed);
                signature.computed.push(ir::Computed {
                    name,
                    ty: None,
                    expr,
                    span,
                });
            }
            Some(Err(problem)) => report.push(problem),
            None => report.push(
                Diagnostic::error(Code::UnsupportedStatement)
                    .message(format!("`{name}` is not a single expression"))
                    .at(path, span, "here")
                    .help("a value in a Weft component holds one expression"),
            ),
        }
    }
}

/// The event a lambda parameter declares: `onLike` declares `like`.
pub(crate) fn event_of(name: &str) -> String {
    let stripped = name.strip_prefix("on").unwrap_or(name);
    let mut chars = stripped.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => name.to_owned(),
    }
}

/// A literal starting value for a piece of state.
/// One value that keeps turning, which is state whose starting value is a loop.
fn read_turning(
    path: &Path,
    property: Node<'_>,
    name: &str,
    span: Span,
    signature: &mut Signature,
    report: &mut Report,
) {
    match turning(property, span, path, &signature.scope) {
        Ok(initial) => {
            signature.scope.bind(name, Binding::State);
            signature.state.push(State {
                name: name.to_owned(),
                ty: Type::Number,
                initial,
                span,
            });
        }
        Err(problem) => report.push(problem),
    }
}

/// Which way a call says a value turns, or nothing where the call is not one of them.
fn turning_of(written: &str) -> Option<ir::Turning> {
    [ir::Turning::Over, ir::Turning::Back, ir::Turning::Once]
        .into_iter()
        .find(|turning| written.starts_with(&format!("{}(", turning.written())))
}

/// How long one turn takes, read from the call a value starts as.
fn turning(
    property: Node<'_>,
    span: Span,
    path: &Path,
    scope: &read_tree::Scope,
) -> Result<Expr, Diagnostic> {
    // A sweep starts over and a breath comes back the way it went; the name says which.
    let call = property
        .find_all("call_expression")
        .into_iter()
        .find(|call| turning_of(call.text().trim_start()).is_some());
    let which = call
        .as_ref()
        .and_then(|call| turning_of(call.text().trim_start()))
        .unwrap_or_default();
    // How long one turn takes, and after it how long it waits before the first one.
    let given: Vec<Node<'_>> = call
        .and_then(|call| call.find("value_arguments"))
        .map(|arguments| arguments.children_of("value_argument"))
        .unwrap_or_default();
    let argument = given.first().copied().ok_or_else(|| {
        Diagnostic::error(Code::StateTypeUnsupported)
            .message("a turn is not told how long one turn takes")
            .at(path, span, "here")
            .help("write `val phase = weftLoop(WeftDuration.settle)`")
    })?;
    // The second argument is how long it waits, how far into its own turn it starts as a share of
    // that turn, or what has to become true for it to run at all; the label says which.
    let second = given.get(1).copied();
    let said = second.map(|node| node.text().trim_start().to_owned());
    let labelled = |word: &str| said.as_deref().is_some_and(|text| text.starts_with(word));
    let (shared, waits_on) = (labelled("share"), labelled("on"));
    // In the component's own scope, not an empty one: what a beat waits on is a property or a
    // value the component worked out, and an empty scope read every one of them as a name from
    // nowhere.
    let read_second = match second {
        Some(node) => Some(Box::new(expr::read(node, scope, path)?)),
        None => None,
    };
    let (after, share, on) = match (shared, waits_on) {
        (true, _) => (None, read_second, None),
        (_, true) => (None, None, read_second),
        _ => (read_second, None, None),
    };
    expr::read(argument, scope, path).map(|duration| Expr::Turn {
        duration: Box::new(duration),
        turning: which,
        after,
        share,
        on,
        span,
    })
}

/// What a state call says it will hold, read from the type written on `mutableStateOf`.
fn held(property: Node<'_>) -> Result<Type, String> {
    property
        .find("type_arguments")
        .and_then(|arguments| arguments.children().into_iter().next())
        .ok_or_else(|| "not told what it will hold".to_owned())
        .and_then(ty::read)
}

fn literal(node: Node<'_>, span: Span) -> Option<Expr> {
    let text = node.text().trim();
    Some(match text {
        // What a value holds before anybody answers. A three-way answer — unanswered, yes, no —
        // is an optional holding nothing, which every platform has.
        "null" => Expr::Nothing { span },
        "true" => Expr::Bool { value: true, span },
        "false" => Expr::Bool { value: false, span },
        other if other.starts_with('"') => Expr::Text {
            value: other.trim_matches('"').to_owned(),
            span,
        },
        // A list written out, usually empty: what a prop a caller may leave out holds when what
        // it holds is a list.
        "listOf()" | "emptyList()" => Expr::List {
            items: Vec::new(),
            span,
        },
        other if other.starts_with("listOf(") && other.ends_with(')') => Expr::List {
            items: other["listOf(".len()..other.len() - 1]
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .filter_map(|item| {
                    item.strip_prefix('"')
                        .and_then(|rest| rest.strip_suffix('"'))
                        .map(|value| Expr::Text {
                            value: value.to_owned(),
                            span,
                        })
                        .or_else(|| {
                            item.parse::<i64>()
                                .ok()
                                .map(|value| Expr::Int { value, span })
                        })
                })
                .collect(),
            span,
        },
        // A default is often a token — `tone: Color = WeftColor.accent`. It is read back as the
        // same token reference, or the prop comes back with no default at all.
        other if other.contains('.') && other.starts_with("Weft") => {
            let (group, rest) = other.split_once('.')?;
            Expr::Token {
                token: ir::TokenRef::new(expr::token_group(group)?, rest.to_owned()),
                span,
            }
        }
        other => {
            if let Ok(value) = other.parse::<i64>() {
                Expr::Int { value, span }
            } else {
                Expr::Number {
                    value: other.trim_end_matches('f').parse().ok()?,
                    span,
                }
            }
        }
    })
}

/// A name the grammar read as one of Kotlin's own modifier words, said as the reason the file
/// could not be read.
///
/// Kotlin lets a value be called `open` or `sealed`, and the compiler takes it. The grammar Weft
/// reads with takes the modifier first, and everything after it stops making sense. The file is
/// valid Kotlin, so saying "could not be parsed" sends somebody looking for a mistake that is not
/// there: naming the word is the whole of what they can act on.
fn misread_modifier(path: &Path, cursor: &read_tree::Cursor) -> Option<Diagnostic> {
    let (word, span) = cursor.misread_modifier()?;
    Some(
        Diagnostic::error(Code::SyntaxError)
            .message(format!(
                "`{word}` is read here as a modifier, not as a name"
            ))
            .at(path, span, "here")
            .help(format!(
                "Kotlin takes `{word}` as a name and so does its compiler, but the grammar Weft \
                 reads with takes the modifier first; call it something else"
            )),
    )
}
