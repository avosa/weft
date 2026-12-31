//! The `SwiftUI` reader: a strict subset of `SwiftUI` views, into the Weft IR.
//!
//! A `*.ui.swift` component is a `struct` conforming to `WeftComponent`: its stored properties
//! are the props, its closures are the events, its `@State` is the local state, and its `body`
//! is the view tree. Anything outside the subset is a diagnostic that names the alternative.
//!
//! The reader needs syntax, not type information, which is what makes a grammar enough and keeps
//! it independent of any Swift toolchain.

mod expr;
mod ty;
mod view;

use std::path::Path;

use diag::{Code, Diagnostic, Report, SourceFile, Span};
use ir::{Binding, Component, Computed, Event, Expr, Language, Param, Prop, State, Type};
use read_tree::{Cursor, Node, Scope};
use tree_sitter::Parser;

/// Parse Swift, or report that its own grammar rejected it.
pub fn parse(source: &str) -> Option<Cursor> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_swift::LANGUAGE.into())
        .ok()?;
    let tree = parser.parse(source, None)?;
    Some(Cursor::new(tree, source))
}

/// Read one component. Returns `None` when something stopped the read; the report says what.
pub fn read(path: &Path, text: &str, report: &mut Report) -> Option<Component> {
    report.add_source(SourceFile::new(path, text));

    let Some(cursor) = parse(text) else {
        report.push(read_tree::syntax_error(path, Span::ZERO, "Swift file"));
        return None;
    };
    if cursor.has_error() {
        // A node the grammar could not read, or one it expected and never found: both are
        // places somebody can go and look, and only the first of them is worth saying.
        let span = cursor.first_error().unwrap_or(Span::ZERO);
        report.push(read_tree::syntax_error(path, span, "Swift file"));
        return None;
    }

    let root = cursor.root();
    let Some(declaration) = component_struct(root) else {
        report.push(
            Diagnostic::error(Code::NotAComponent)
                .message("this file declares no Weft component")
                .at(path, root.span(), "here")
                .help("a component is a `struct` conforming to `WeftComponent`"),
        );
        return None;
    };

    let name = declaration
        .child_of("type_identifier")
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
                    "rename the struct to `{expected}`, or rename the file"
                )),
        );
        return None;
    }

    let mut signature = Signature::default();
    let body = read_members(path, declaration, &mut signature, report)?;

    let reader = view::View {
        path,
        scope: &signature.scope,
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
        language: Language::known(Language::SWIFT),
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

/// Every module a source imports besides `SwiftUI`, as the models it brings in.
///
/// `SwiftUI` is the dialect itself. Anything else is the app's own module, and the types a
/// component reads from it are the models the other two targets have to import by name.
/// Frameworks that belong to the platform rather than to the application. Every target writes its
/// own arrangement toolkit, so an import of one of these says nothing a component carries.
const PLATFORM_MODULES: [&str; 9] = [
    "SwiftUI",
    "Foundation",
    "UIKit",
    "Combine",
    "Observation",
    "CoreGraphics",
    "CoreFoundation",
    "Dispatch",
    "OSLog",
];

fn model_imports(root: Node<'_>) -> Vec<ir::Import> {
    let mut out = Vec::new();
    for node in root.find_all("import_declaration") {
        let text = node.text();
        let Some(module) = text.split_whitespace().nth(1) else {
            continue;
        };
        // The frameworks a platform arranges and runs with are Weft's to write, per target:
        // carried across, one of these landed at the top of a Kotlin file that could never
        // compile. What a component does need carried is the application's own model types.
        if PLATFORM_MODULES.contains(&module) {
            continue;
        }
        // A model type is named after the module it comes from: `import Core.LiveGift` names one,
        // `import Core` names the module every model in the file comes from.
        if let Some((module, name)) = module.rsplit_once('.') {
            out.push(ir::Import {
                name: name.to_owned(),
                module: module.to_owned(),
            });
        }
    }
    out
}

/// A component's name is its file name without the extension.
pub fn component_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        // Everything from the first dot is extension: `Card.ui.swift` and an application's own
        // `Card.swift` both name a component called `Card`.
        .map(|name| name.split('.').next().unwrap_or(name).to_owned())
        .unwrap_or_default()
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
        if !matches!(child.kind(), "comment" | "multiline_comment") {
            break;
        }
        lines.push(child.text().to_owned());
    }
    lines.reverse();
    diag::doc_text(&lines.join("\n"))
}

/// The struct a file declares as a Weft component.
fn component_struct(root: Node<'_>) -> Option<Node<'_>> {
    root.find_all("class_declaration")
        .into_iter()
        .find(|declaration| {
            declaration
                .child_of("inheritance_specifier")
                .is_some_and(|specifier| specifier.text().contains("WeftComponent"))
        })
}

/// Everything a component's members declare.
#[derive(Default)]
struct Signature {
    props: Vec<Prop>,
    events: Vec<Event>,
    state: Vec<State>,
    computed: Vec<Computed>,
    scope: Scope,
    fixed_layout: bool,
}

/// Read every member, and hand back the body's block.
fn read_members<'a>(
    path: &Path,
    declaration: Node<'a>,
    signature: &mut Signature,
    report: &mut Report,
) -> Option<Node<'a>> {
    let body = declaration.child_of("class_body")?;
    let mut found: Option<Node<'a>> = None;

    // A nested `enum Size: String` is how Swift names a prop's fixed set, and Weft keeps the
    // cases so every target can check them.
    let enums = enums_in(body);

    for property in body.children_of("property_declaration") {
        let name = property
            .child_of("pattern")
            .map(|pattern| pattern.text().to_owned())
            .unwrap_or_default();
        if name == "body" {
            found = property.child_of("computed_property");
            continue;
        }
        if name == "weftFixedLayout" {
            signature.fixed_layout = property.text().contains("true");
            continue;
        }
        read_property(path, property, &name, &enums, signature, report);
    }

    if found.is_none() {
        report.push(
            Diagnostic::error(Code::MissingTemplate)
                .message("this component has no `body`")
                .at(path, declaration.span(), "declared here")
                .help("add `var body: some View { … }`"),
        );
    }
    found
}

/// A model type that names one of the struct's own enums is that set of cases.
fn named_enum(ty: Type, enums: &[(String, Vec<String>)]) -> Type {
    match ty {
        Type::Model { ref name, .. } => match enums.iter().find(|(known, _)| known == name) {
            Some((_, cases)) => Type::Enum {
                cases: cases.clone(),
            },
            None => ty,
        },
        Type::List { of } => Type::list(named_enum(*of, enums)),
        Type::Optional { of } => Type::optional(named_enum(*of, enums)),
        other => other,
    }
}

/// Every nested enum of string cases the struct declares, by name.
fn enums_in(body: Node<'_>) -> Vec<(String, Vec<String>)> {
    let mut found = Vec::new();
    for declaration in body.children_of("class_declaration") {
        let Some(enumeration) = declaration.child_of("enum_class_body") else {
            continue;
        };
        let Some(name) = declaration
            .child_of("type_identifier")
            .map(|node| node.text().to_owned())
        else {
            continue;
        };
        // The identifier is looked for anywhere inside the entry rather than directly under it: a
        // line of documentation above a case sits inside the entry too and pushed the name a level
        // down, so a documented enum read as having no cases at all — and a prop typed by it was
        // then not an enum, which turned off the check that a case is one the enum really has.
        // Documenting your cases quietly removed the protection on them.
        let cases: Vec<String> = enumeration
            .children_of("enum_entry")
            .into_iter()
            .filter_map(|entry| {
                entry
                    .child_of("simple_identifier")
                    .or_else(|| entry.find("simple_identifier"))
                    .map(|node| node.text().to_owned())
            })
            .collect();
        if !cases.is_empty() {
            found.push((name, cases));
        }
    }
    found
}

/// One `@State` member, which holds its type in its starting value.
fn read_state(
    path: &Path,
    property: Node<'_>,
    name: &str,
    signature: &mut Signature,
    report: &mut Report,
) {
    let span = property.span();
    // A loop is what a value starts as when it is to keep turning: `weftLoop(WeftDuration.settle)`
    // is a number going from nothing to one over that time, again and again.
    let turned = match turning(property, span, path, &signature.scope) {
        Some(Ok(expr)) => Some(expr),
        Some(Err(problem)) => {
            report.push(problem);
            return;
        }
        None => None,
    };
    let initial = turned.or_else(|| {
        property
            .children()
            .into_iter()
            .find_map(|child| literal(child, span))
    });
    let Some(initial) = initial else {
        report.push(
            Diagnostic::error(Code::StateTypeUnsupported)
                .message(format!("`{name}` has no starting value"))
                .at(path, span, "here")
                .help("write `@State private var expanded = false`"),
        );
        return;
    };
    let ty = match &initial {
        Expr::Int { .. } => Type::Int,
        // A turn of a loop is a share of the way round, from nothing to one.
        Expr::Number { .. } | Expr::Turn { .. } => Type::Number,
        Expr::Text { .. } => Type::Text,
        // Nothing says nothing about what the value will hold, so the annotation is what says it:
        // `@State private var theyAreHere: Bool? = nil`.
        Expr::Nothing { .. } => {
            let held = property
                .child_of("type_annotation")
                .ok_or_else(|| "not told what it will hold".to_owned())
                .and_then(ty::read);
            match held {
                Ok(ty) => ty,
                Err(message) => {
                    report.push(
                        Diagnostic::error(Code::StateTypeUnsupported)
                            .message(format!("`{name}` starts empty and is {message}"))
                            .at(path, span, "here")
                            .help("write the type, as in `@State private var asked: Bool? = nil`"),
                    );
                    return;
                }
            }
        }
        _ => Type::Bool,
    };
    signature.scope.bind(name, Binding::State);
    signature.state.push(State {
        name: name.to_owned(),
        ty,
        initial,
        span,
    });
}

/// One computed member, which holds one expression.
fn read_computed(
    path: &Path,
    computed: Node<'_>,
    name: &str,
    signature: &mut Signature,
    report: &mut Report,
) {
    let span = computed.span();
    let expr = computed
        .child_of("statements")
        .and_then(|statements| statements.children().first().copied())
        .map(|node| expr::read(node, &signature.scope, path));
    match expr {
        Some(Ok(expr)) => {
            signature.scope.bind(name, Binding::Computed);
            signature.computed.push(Computed {
                name: name.to_owned(),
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
                .help("a computed property in a Weft component holds one expression"),
        ),
    }
}

/// One member, as the prop, event, state or computed value it stands for.
fn read_property(
    path: &Path,
    property: Node<'_>,
    name: &str,
    enums: &[(String, Vec<String>)],
    signature: &mut Signature,
    report: &mut Report,
) {
    let span = property.span();
    if name.is_empty() {
        return;
    }
    if signature.scope.has(name) {
        report.push(
            Diagnostic::error(Code::DuplicateDeclaration)
                .message(format!("`{name}` is declared twice"))
                .at(path, span, "and again here")
                .help("props, events, state and computed values share one namespace"),
        );
        return;
    }

    // `content` is the children a caller passes, which the body says it draws with a `Slot`.
    if name == "content" {
        return;
    }

    let modifiers = property
        .child_of("modifiers")
        .map(|node| node.text())
        .unwrap_or_default();
    let annotation = property.child_of("type_annotation");

    // `@State` is local state, whatever its type says.
    if modifiers.contains("@State") {
        read_state(path, property, name, signature, report);
        return;
    }

    // A computed property with no annotation is a derived value.
    if let Some(computed) = property.child_of("computed_property") {
        read_computed(path, computed, name, signature, report);
        return;
    }

    let Some(annotation) = annotation else {
        report.push(
            Diagnostic::error(Code::PropTypeUnsupported)
                .message(format!("`{name}` has no type"))
                .at(path, span, "here")
                .help("every property is typed, so the generated Kotlin and Vue agree"),
        );
        return;
    };

    match ty::read(annotation).map(|ty| named_enum(ty, enums)) {
        // A closure is an event: `var onLike: () -> Void` declares `like`.
        Ok(Type::Callback { params }) => {
            let event = event_of(name);
            signature.scope.bind(name, Binding::Prop);
            let named = ty::names(annotation);
            signature.events.push(Event {
                name: event,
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
            // `var compact: Bool = false` is a prop a caller may leave out, and the value it is
            // left out for travels with it to every platform.
            // A default is a literal or a token: `var tint: Color = WeftColor.irisDeep` is as
            // much a value a caller may leave out as `var compact: Bool = false` is.
            let default = property.children().into_iter().find_map(|child| {
                literal(child, span)
                    .or_else(|| token(child, span))
                    .or_else(|| case_name(child, span))
            });
            signature.scope.bind(name, Binding::Prop);
            let default = Component::widened(default, &ty);
            signature.props.push(Prop {
                name: name.to_owned(),
                ty,
                default,
                doc: None,
                span,
            });
        }
        Err(message) => report.push(match message.strip_prefix(ty::TOKEN_SET) {
            Some(set) => Diagnostic::error(Code::TokenNamespaceAsType)
                .message(format!("`{name}` is declared as {set}"))
                .at(path, span, "here")
                .help(
                    "declare it as the kind of value it holds — `Color`, `WeftLength`, \
                     `WeftCorner`, `WeftTextStyle`, `WeftSeconds`, `WeftFill` — and give it a \
                     token from that set as its default",
                ),
            None => Diagnostic::error(Code::PropTypeUnsupported)
                .message(format!("`{name}` is {message}"))
                .at(path, span, "here")
                .help(
                    "a prop is text, a number, a boolean, an imported model, a list of those, or \
                     a closure for a callback",
                ),
        }),
    }
}

/// A default that names one of an enum's own cases: `var weight: Weight = .sum`.
///
/// An enum reaches every platform as the word itself, so the case a prop falls back to is that
/// word. Reading only literals and tokens here dropped the default silently, and a prop a caller
/// could leave out became one they could not.
fn case_name(node: Node<'_>, span: Span) -> Option<Expr> {
    let text = node.text().trim().to_owned();
    let name = text.strip_prefix('.')?;
    if name.is_empty()
        || !name
            .chars()
            .all(|held| held.is_alphanumeric() || held == '_')
    {
        return None;
    }
    Some(Expr::Text {
        value: name.to_owned(),
        span,
    })
}

/// The event a closure name declares: `onLike` declares `like`.
pub(crate) fn event_of(name: &str) -> String {
    let stripped = name.strip_prefix("on").unwrap_or(name);
    let mut chars = stripped.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => name.to_owned(),
    }
}

/// A literal starting value for a piece of state.
/// A design token written as its group and name, such as `WeftColor.irisDeep`.
fn token(node: Node<'_>, span: Span) -> Option<Expr> {
    if node.kind() != "navigation_expression" {
        return None;
    }
    let text = node.text();
    let (group, rest) = text.split_once('.')?;
    let kind = expr::token_group(group)?;
    Some(Expr::Token {
        token: ir::TokenRef::new(kind, rest.to_owned()),
        span,
    })
}

/// The call a value starts as, where that call is one that moves it rather than a number.
fn turning(
    property: Node<'_>,
    span: Span,
    path: &Path,
    scope: &Scope,
) -> Option<Result<Expr, Diagnostic>> {
    // A sweep starts over, a breath comes back the way it went, and a badge arriving pops once;
    // the name says which.
    let call = property
        .find_all("call_expression")
        .into_iter()
        .find(|call| turning_of(call.text().trim_start()).is_some())?;
    let which = turning_of(call.text().trim_start()).unwrap_or_default();
    // How long one turn takes, and after it how long it waits before the first one.
    let given: Vec<Node<'_>> = call
        .find("value_arguments")
        .map(|arguments| arguments.children_of("value_argument"))
        .unwrap_or_default();
    let Some(argument) = given.first().copied() else {
        return Some(Err(Diagnostic::error(Code::StateTypeUnsupported)
            .message("a turn is not told how long one turn takes")
            .at(path, span, "here")
            .help("write `weftLoop(WeftDuration.settle)`")));
    };
    // The second argument is how long it waits, how far into its own turn it starts as a share of
    // that turn, or what has to become true for it to run at all; the label says which.
    let second = given.get(1).copied();
    let said = second.map(|node| node.text().trim_start().to_owned());
    let labelled = |word: &str| said.as_deref().is_some_and(|text| text.starts_with(word));
    let (shared, waits_on) = (labelled("share"), labelled("on"));
    let read_second = match second {
        Some(node) => match expr::read(node, scope, path) {
            Ok(value) => Some(Box::new(value)),
            Err(problem) => return Some(Err(problem)),
        },
        None => None,
    };
    let (after, share, on) = match (shared, waits_on) {
        (true, _) => (None, read_second, None),
        (_, true) => (None, None, read_second),
        _ => (read_second, None, None),
    };
    Some(
        expr::read(argument, scope, path).map(|duration| Expr::Turn {
            duration: Box::new(duration),
            turning: which,
            after,
            share,
            on,
            span,
        }),
    )
}

/// Which way a call says a value turns, or nothing where the call is not one of them.
fn turning_of(written: &str) -> Option<ir::Turning> {
    [ir::Turning::Over, ir::Turning::Back, ir::Turning::Once]
        .into_iter()
        .find(|turning| written.starts_with(&format!("{}(", turning.written())))
}

fn literal(node: Node<'_>, span: Span) -> Option<Expr> {
    Some(match node.kind() {
        "boolean_literal" => Expr::Bool {
            value: node.text() == "true",
            span,
        },
        "integer_literal" => Expr::Int {
            value: node.text().parse().ok()?,
            span,
        },
        "real_literal" => Expr::Number {
            value: node.text().parse().ok()?,
            span,
        },
        "line_string_literal" => Expr::Text {
            value: expr::string_text(node),
            span,
        },
        // What a value holds before anybody answers. A three-way answer — unanswered, yes, no —
        // is an optional holding nothing, which every platform has.
        "nil_literal" | "nil" => Expr::Nothing { span },
        // `var names: [String] = []` is a prop a caller may leave out, and what it is left out
        // for is the empty list. A list written with things in it is a default too.
        "array_literal" | "collection_literal" => Expr::List {
            items: node
                .children()
                .into_iter()
                .filter_map(|child| literal(child, span))
                .collect(),
            span,
        },
        _ => return None,
    })
}
