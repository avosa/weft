//! Reading `<script setup lang="ts">`: imports, `defineProps`, `defineEmits`, `ref` and
//! `computed`. Everything else stays in a native view model.

use std::path::Path;

use diag::{Code, Diagnostic, Report, Span};
use ir::{Binding, Computed, Event, Expr, Import, Param, Prop, State, Type};
use oxc_allocator::Allocator;
use oxc_ast::ast;
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::expr::{self, Scope};
use crate::sfc::Block;

/// One script block: where it came from, its text, and where that text sits in the file.
#[derive(Clone, Copy)]
struct Text<'a> {
    path: &'a Path,
    source: &'a str,
    offset: u32,
}

/// The comment a script opens with, which documents the component.
///
/// A person writing a component says what it is for at the top of the script, so that is where
/// Weft reads it from, and every target's generated file carries it.
fn leading_doc(source: &str) -> Option<String> {
    let mut lines: Vec<&str> = Vec::new();
    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() && lines.is_empty() {
            continue;
        }
        if line.starts_with("//") || line.starts_with("/*") || line.starts_with('*') {
            lines.push(line);
            continue;
        }
        break;
    }
    diag::doc_text(&lines.join("\n"))
}

/// Everything the script declares.
#[derive(Debug, Default)]
pub struct Script {
    /// What the component is for, from a leading comment.
    pub doc: Option<String>,
    /// Model types the props refer to.
    pub imports: Vec<Import>,
    /// Declared props.
    pub props: Vec<Prop>,
    /// Declared events.
    pub events: Vec<Event>,
    /// Declared local state.
    pub state: Vec<State>,
    /// Declared derived values.
    pub computed: Vec<Computed>,
    /// Whether the author confirmed the component draws the same at every width.
    pub fixed_layout: bool,
    /// The names the template may read.
    pub scope: Scope,
}

/// Modules that belong to the platform rather than to the application. Every target writes its own
/// arrangement toolkit, so an import from one of these says nothing a component carries.
const PLATFORM_MODULES: [&str; 5] = [
    "vue",
    "vue-router",
    "pinia",
    "vue-demi",
    "@vue/runtime-core",
];

/// Read the script block of `text`.
pub fn read(path: &Path, text: &str, block: &Block, report: &mut Report) -> Option<Script> {
    let source = &text[block.span.range()];
    let offset = block.span.start;

    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if !parsed.diagnostics.is_empty() {
        for diagnostic in &parsed.diagnostics {
            let message = diagnostic.to_string();
            report.push(
                Diagnostic::error(Code::SyntaxError)
                    .message(message.lines().next().unwrap_or(&message).to_owned())
                    .at(path, Span::new(offset, offset), "in this script"),
            );
        }
        return None;
    }

    let mut script = Script {
        doc: leading_doc(source),
        ..Script::default()
    };
    let block = Text {
        path,
        source,
        offset,
    };
    let at = |span: oxc_span::Span| Span::new(offset + span.start, offset + span.end);

    for statement in &parsed.program.body {
        match statement {
            ast::Statement::ImportDeclaration(declaration) => {
                let module = declaration.source.value.display().to_string();
                // The framework a platform arranges and reacts with is Weft's to write, per
                // target: carried across, a `from 'vue'` landed at the top of a Swift file that
                // could never compile. What a component does need carried is the application's
                // own model types.
                if PLATFORM_MODULES.contains(&module.as_str()) {
                    continue;
                }
                // A value import brings in nothing Weft can write; only types cross the boundary.
                let Some(specifiers) = &declaration.specifiers else {
                    continue;
                };
                for specifier in specifiers {
                    let name = specifier.name();
                    if !name.is_empty() {
                        script.imports.push(Import {
                            name: name.to_string(),
                            module: module.clone(),
                        });
                    }
                }
            }
            ast::Statement::VariableDeclaration(declaration) => {
                for declarator in &declaration.declarations {
                    read_declarator(declarator, &at, block, &mut script, report);
                }
            }
            ast::Statement::ExpressionStatement(statement) => {
                read_bare_call(path, &statement.expression, &at, &mut script, report);
            }
            other => report.push(
                Diagnostic::error(Code::UnsupportedStatement)
                    .message("a Weft script holds declarations only")
                    .at(path, at(statement_span(other)), "here")
                    .help(
                        "keep props, events, `ref` and `computed` here, and move anything else \
                         to a native view model",
                    ),
            ),
        }
    }

    Some(script)
}

/// Read one `const x = ...` declaration.
fn read_declarator(
    declarator: &ast::VariableDeclarator,
    at: &impl Fn(oxc_span::Span) -> Span,
    block: Text<'_>,
    script: &mut Script,
    report: &mut Report,
) {
    let path = block.path;
    let name = declarator
        .id
        .get_identifier_name()
        .map(|n| n.as_str().to_owned());
    let Some(init) = &declarator.init else {
        report.push(
            Diagnostic::error(Code::UnsupportedStatement)
                .message("a declaration in a Weft script always has a value")
                .at(path, at(declarator.span), "here"),
        );
        return;
    };
    let ast::Expression::CallExpression(call) = init else {
        report.push(
            Diagnostic::error(Code::UnsupportedStatement)
                .message("a Weft script declares props, events, `ref` and `computed`")
                .at(path, at(declarator.span), "here")
                .help("move a plain value to a prop, or to a native view model"),
        );
        return;
    };
    let ast::Expression::Identifier(callee) = &call.callee else {
        report.push(
            Diagnostic::error(Code::UnsupportedStatement)
                .message("a Weft script declares props, events, `ref` and `computed`")
                .at(path, at(declarator.span), "here"),
        );
        return;
    };

    match callee.name.as_str() {
        "defineProps" => read_props(path, call, at, script, report),
        "withDefaults" => read_defaulted_props(path, call, at, script, report),
        "defineEmits" => read_events(path, call, at, script, report),
        "ref" => {
            if let Some(name) = name {
                read_state(path, &name, call, at, script, report);
            }
        }
        // A loop is what a value starts as when it is to keep turning: `weftLoop(duration.settle)`
        // is a number going from nothing to one over that time, again and again.
        "weftLoop" | "weftSway" | "weftOnce" => {
            if let Some(name) = name {
                let turning = turning_of(callee.name.as_str()).unwrap_or_default();
                read_loop(path, &name, call, at, script, report, turning);
            }
        }
        "computed" => {
            if let Some(name) = name {
                read_computed(&name, call, at, block, script, report);
            }
        }
        other => {
            let allowed = [
                "defineProps",
                "withDefaults",
                "defineEmits",
                "ref",
                "computed",
            ];
            let mut diagnostic = Diagnostic::error(Code::UnsupportedStatement)
                .message(format!("`{other}` is not something a Weft script calls"))
                .at(path, at(call.span), "here");
            diagnostic = match diag::closest(other, allowed) {
                Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                None => diagnostic
                    .help("a script calls `defineProps`, `defineEmits`, `ref` and `computed`"),
            };
            report.push(diagnostic);
        }
    }
}

/// `withDefaults(defineProps<{...}>(), { compact: false })`: the props, then the value each one
/// takes when a caller leaves it out.
fn read_defaulted_props(
    path: &Path,
    call: &ast::CallExpression,
    at: &impl Fn(oxc_span::Span) -> Span,
    script: &mut Script,
    report: &mut Report,
) {
    let Some(ast::Expression::CallExpression(inner)) =
        call.arguments.first().and_then(|a| a.as_expression())
    else {
        report.push(
            Diagnostic::error(Code::PropTypeUnsupported)
                .message("`withDefaults` wraps a `defineProps` call")
                .at(path, at(call.span), "here")
                .help("write `withDefaults(defineProps<{ compact?: boolean }>(), { compact: false })`"),
        );
        return;
    };
    read_props(path, inner, at, script, report);

    let Some(ast::Expression::ObjectExpression(object)) =
        call.arguments.get(1).and_then(|a| a.as_expression())
    else {
        return;
    };
    for property in &object.properties {
        let ast::ObjectPropertyKind::ObjectProperty(property) = property else {
            continue;
        };
        let Some(name) = property
            .key
            .static_name()
            .and_then(|n| n.as_str().map(ToOwned::to_owned))
        else {
            continue;
        };
        let Some(value) = literal(&property.value, at(property.span)) else {
            continue;
        };
        if let Some(prop) = script.props.iter_mut().find(|prop| prop.name == name) {
            // TypeScript marks a prop a caller may leave out with `?`; a default means it is
            // never actually absent, so the type is the one underneath.
            if let ir::Type::Optional { of } = &prop.ty {
                prop.ty = (**of).clone();
            }
            prop.default = ir::Component::widened(Some(value), &prop.ty);
        }
    }
}

/// `defineOptions({ fixedLayout: true })` is the one bare call a script may make.
fn read_bare_call(
    path: &Path,
    expression: &ast::Expression,
    at: &impl Fn(oxc_span::Span) -> Span,
    script: &mut Script,
    report: &mut Report,
) {
    let ast::Expression::CallExpression(call) = expression else {
        report.push(
            Diagnostic::error(Code::UnsupportedStatement)
                .message("a Weft script holds declarations only")
                .at(path, at(expression_span(expression)), "here"),
        );
        return;
    };
    let name = match &call.callee {
        ast::Expression::Identifier(callee) => callee.name.as_str(),
        _ => "",
    };
    match name {
        "defineProps" => read_props(path, call, at, script, report),
        // A script may call these without keeping what they return, since a template reads a prop
        // by name either way.
        "withDefaults" => read_defaulted_props(path, call, at, script, report),
        "defineEmits" => read_events(path, call, at, script, report),
        "defineOptions" => {
            let fixed = call
                .arguments
                .first()
                .and_then(|a| a.as_expression())
                .and_then(|e| match e {
                    ast::Expression::ObjectExpression(object) => Some(object),
                    _ => None,
                })
                .is_some_and(|object| {
                    object.properties.iter().any(|property| {
                        let ast::ObjectPropertyKind::ObjectProperty(property) = property else {
                            return false;
                        };
                        let key = property
                            .key
                            .static_name()
                            .and_then(|k| k.as_str().map(ToOwned::to_owned))
                            .unwrap_or_default();
                        matches!(key.as_str(), "fixedLayout" | "fixed-layout")
                            && matches!(
                                &property.value,
                                ast::Expression::BooleanLiteral(value) if value.value
                            )
                    })
                });
            script.fixed_layout = fixed;
        }
        other => report.push(
            Diagnostic::error(Code::UnsupportedStatement)
                .message(format!("`{other}` is not something a Weft script calls"))
                .at(path, at(call.span), "here")
                .help(
                    "a script calls `defineProps`, `withDefaults`, `defineEmits`, \
                     `defineOptions`, `ref` and `computed`",
                ),
        ),
    }
}

/// `defineProps<{ post: Post; lines?: number }>()`.
fn read_props(
    path: &Path,
    call: &ast::CallExpression,
    at: &impl Fn(oxc_span::Span) -> Span,
    script: &mut Script,
    report: &mut Report,
) {
    let Some(members) = type_literal(call) else {
        report.push(
            Diagnostic::error(Code::PropTypeUnsupported)
                .message("`defineProps` takes its props as a type")
                .at(path, at(call.span), "here")
                .help("write `defineProps<{ post: Post }>()`"),
        );
        return;
    };

    for member in members {
        let ast::TSSignature::TSPropertySignature(property) = member else {
            report.push(
                Diagnostic::error(Code::PropTypeUnsupported)
                    .message("a prop is a name and a type")
                    .at(path, at(signature_span(member)), "here"),
            );
            continue;
        };
        let Some(name) = property
            .key
            .static_name()
            .and_then(|n| n.as_str().map(ToOwned::to_owned))
        else {
            continue;
        };
        let Some(annotation) = &property.type_annotation else {
            report.push(
                Diagnostic::error(Code::PropTypeUnsupported)
                    .message(format!("`{name}` has no type"))
                    .at(path, at(property.span), "here")
                    .help("every prop is typed, so the generated Swift and Kotlin agree"),
            );
            continue;
        };
        let span = at(property.span);
        match lower_type(&annotation.type_annotation, &script.imports) {
            Ok(mut ty) => {
                if property.optional {
                    ty = Type::optional(ty);
                }
                if declared(script, &name) {
                    report.push(duplicate(path, &name, span));
                    continue;
                }
                script.scope.bind(&name, Binding::Prop);
                script.props.push(Prop {
                    name,
                    ty,
                    default: None,
                    doc: None,
                    span,
                });
            }
            Err(message) => report.push(
                Diagnostic::error(Code::PropTypeUnsupported)
                    .message(format!("`{name}` is {message}"))
                    .at(path, span, "here")
                    .help(
                        "a prop is text, a number, a boolean, a union of string literals, an \
                         imported model, a list of those, or a callback",
                    ),
            ),
        }
    }
}

/// `defineEmits<{ like: []; open: [id: string] }>()`.
fn read_events(
    path: &Path,
    call: &ast::CallExpression,
    at: &impl Fn(oxc_span::Span) -> Span,
    script: &mut Script,
    report: &mut Report,
) {
    let Some(members) = type_literal(call) else {
        report.push(
            Diagnostic::error(Code::PropTypeUnsupported)
                .message("`defineEmits` takes its events as a type")
                .at(path, at(call.span), "here")
                .help("write `defineEmits<{ like: [] }>()`"),
        );
        return;
    };

    for member in members {
        let ast::TSSignature::TSPropertySignature(property) = member else {
            continue;
        };
        let Some(name) = property
            .key
            .static_name()
            .and_then(|n| n.as_str().map(ToOwned::to_owned))
        else {
            continue;
        };
        let span = at(property.span);
        let mut params = Vec::new();
        if let Some(annotation) = &property.type_annotation
            && let ast::TSType::TSTupleType(tuple) = &annotation.type_annotation
        {
            for (i, element) in tuple.element_types.iter().enumerate() {
                let (label, ty) = match element {
                    ast::TSTupleElement::TSNamedTupleMember(named) => (
                        named.label.name.as_str().to_owned(),
                        named.element_type.as_ts_type(),
                    ),
                    other => (format!("value{i}"), other.as_ts_type()),
                };
                let Some(ty) = ty else { continue };
                match lower_type(ty, &script.imports) {
                    Ok(ty) => params.push(Param { name: label, ty }),
                    Err(message) => report.push(
                        Diagnostic::error(Code::PropTypeUnsupported)
                            .message(format!("the payload of `{name}` is {message}"))
                            .at(path, span, "here"),
                    ),
                }
            }
        }
        // An event does not collide with a prop of the same name. Every target prefixes an event
        // with `on` — `onEdited` beside `edited` in all three — so a component may declare a prop
        // saying a thing was edited and an event saying somebody wants to edit it. Weft writes
        // exactly that pair, and refusing to read it back meant Weft could not read its own Vue.
        if script.events.iter().any(|event| event.name == name) {
            report.push(duplicate(path, &name, span));
            continue;
        }
        script.scope.bind(&name, Binding::Prop);
        script.events.push(Event { name, params, span });
    }
}

/// Which way a call says a value turns, or nothing where the call is not one of them.
fn turning_of(written: &str) -> Option<ir::Turning> {
    [ir::Turning::Over, ir::Turning::Back, ir::Turning::Once]
        .into_iter()
        .find(|turning| turning.written() == written)
}

/// `const phase = weftLoop(duration.settle)`: a number going round for as long as it is drawn.
fn read_loop(
    path: &Path,
    name: &str,
    call: &ast::CallExpression,
    at: &impl Fn(oxc_span::Span) -> Span,
    script: &mut Script,
    report: &mut Report,
    turning: ir::Turning,
) {
    let span = at(call.span);
    let Some(argument) = call.arguments.first().and_then(|a| a.as_expression()) else {
        report.push(
            Diagnostic::error(Code::StateTypeUnsupported)
                .message("a turn is not told how long one turn takes")
                .at(path, span, "here")
                .help("write `weftLoop(duration.settle)`"),
        );
        return;
    };
    let duration = match expr::lower_parsed(argument, "", span, &script.scope, path) {
        Ok(duration) => duration,
        Err(problem) => {
            report.push(problem);
            return;
        }
    };
    // After how long one turn takes comes how long it waits before the first one, how far into its
    // own turn it starts as a share of that turn, or what has to become true for it to run at all.
    // TypeScript has no argument labels, so each of the latter two is written as the one thing it
    // could be: `weftLoop(duration.ripple, { share: 0.33 })`, `weftOnce(duration.quick, { when: over })`.
    let mut after = None;
    let mut share = None;
    let mut on = None;
    if let Some(held) = call.arguments.get(1).and_then(|a| a.as_expression()) {
        let named = |word: &str| match held {
            ast::Expression::ObjectExpression(object) => {
                object
                    .properties
                    .iter()
                    .find_map(|property| match property {
                        ast::ObjectPropertyKind::ObjectProperty(one)
                            if one
                                .key
                                .static_name()
                                .is_some_and(|held| held.as_str() == Some(word)) =>
                        {
                            Some(&one.value)
                        }
                        _ => None,
                    })
            }
            _ => None,
        };
        let (held, into) = match (named("share"), named("on")) {
            (Some(value), _) => (value, &mut share),
            (_, Some(value)) => (value, &mut on),
            _ => (held, &mut after),
        };
        match expr::lower_parsed(held, "", span, &script.scope, path) {
            Ok(value) => *into = Some(Box::new(value)),
            Err(problem) => {
                report.push(problem);
                return;
            }
        }
    }
    if declared(script, name) {
        report.push(duplicate(path, name, span));
        return;
    }
    script.scope.bind(name, Binding::State);
    script.state.push(State {
        name: name.to_owned(),
        ty: Type::Number,
        initial: Expr::Turn {
            duration: Box::new(duration),
            turning,
            after,
            share,
            on,
            span,
        },
        span,
    });
}

/// `const expanded = ref(false)`.
fn read_state(
    path: &Path,
    name: &str,
    call: &ast::CallExpression,
    at: &impl Fn(oxc_span::Span) -> Span,
    script: &mut Script,
    report: &mut Report,
) {
    let span = at(call.span);
    let Some(argument) = call.arguments.first().and_then(|a| a.as_expression()) else {
        report.push(
            Diagnostic::error(Code::StateTypeUnsupported)
                .message(format!("`{name}` has no starting value"))
                .at(path, span, "here")
                .help("write `ref(false)`, so every platform can type the state"),
        );
        return;
    };
    let Some(initial) = literal(argument, span) else {
        report.push(
            Diagnostic::error(Code::StateTypeUnsupported)
                .message(format!("`{name}` starts from something Weft cannot type"))
                .at(path, span, "here")
                .help("local state starts from text, a number, a boolean or a name"),
        );
        return;
    };
    let ty = match &initial {
        Expr::Int { .. } => Type::Int,
        Expr::Number { .. } => Type::Number,
        Expr::Text { .. } => Type::Text,
        // Nothing says nothing about what the value will hold, so the type written on the call is
        // what says it: `ref<boolean | null>(null)`.
        Expr::Nothing { .. } => {
            let held = call
                .type_arguments
                .as_ref()
                .and_then(|arguments| arguments.params.first())
                .ok_or_else(|| "not told what it will hold".to_owned())
                .and_then(|ty| lower_type(ty, &script.imports));
            match held {
                Ok(ty) => ty,
                Err(message) => {
                    report.push(
                        Diagnostic::error(Code::StateTypeUnsupported)
                            .message(format!("`{name}` starts empty and is {message}"))
                            .at(path, span, "here")
                            .help("write the type on the call, as in `ref<boolean | null>(null)`"),
                    );
                    return;
                }
            }
        }
        // Only a literal reaches here, and a boolean is the one left.
        _ => Type::Bool,
    };
    if declared(script, name) {
        report.push(duplicate(path, name, span));
        return;
    }
    script.scope.bind(name, Binding::State);
    script.state.push(State {
        name: name.to_owned(),
        ty,
        initial,
        span,
    });
}

/// `const label = computed(() => props.post.title)`.
fn read_computed(
    name: &str,
    call: &ast::CallExpression,
    at: &impl Fn(oxc_span::Span) -> Span,
    block: Text<'_>,
    script: &mut Script,
    report: &mut Report,
) {
    let (path, source, offset) = (block.path, block.source, block.offset);
    let span = at(call.span);
    let body = call
        .arguments
        .first()
        .and_then(|a| a.as_expression())
        .and_then(|e| match e {
            ast::Expression::ArrowFunctionExpression(arrow) => Some(arrow),
            _ => None,
        })
        .and_then(|arrow| arrow.get_expression());
    let Some(body) = body else {
        report.push(
            Diagnostic::error(Code::UnsupportedStatement)
                .message(format!("`{name}` is not a single expression"))
                .at(path, span, "here")
                .help("write `computed(() => props.post.title)`"),
        );
        return;
    };

    if declared(script, name) {
        report.push(duplicate(path, name, span));
        return;
    }
    // The body is lowered against the scope as it stands, so a computed value reads a prop or a
    // piece of state declared above it, and never one declared below.
    let expr =
        match expr::lower_parsed(body, source, Span::new(offset, offset), &script.scope, path) {
            Ok(expr) => expr,
            Err(error) => {
                report.push(error);
                return;
            }
        };
    script.scope.bind(name, Binding::Computed);
    script.computed.push(Computed {
        name: name.to_owned(),
        ty: None,
        expr,
        span,
    });
}

/// The type arguments of `defineProps<{...}>()`, when it has a single type literal.
fn type_literal<'a>(call: &'a ast::CallExpression<'a>) -> Option<&'a [ast::TSSignature<'a>]> {
    let arguments = call.type_arguments.as_ref()?;
    let first = arguments.params.first()?;
    match first {
        ast::TSType::TSTypeLiteral(literal) => Some(&literal.members),
        _ => None,
    }
}

/// Lower a TypeScript type into the IR's type system.
fn lower_type(ty: &ast::TSType, imports: &[Import]) -> Result<Type, String> {
    Ok(match ty {
        ast::TSType::TSStringKeyword(_) => Type::Text,
        ast::TSType::TSNumberKeyword(_) => Type::Number,
        ast::TSType::TSBooleanKeyword(_) => Type::Bool,
        ast::TSType::TSArrayType(array) => Type::list(lower_type(&array.element_type, imports)?),
        ast::TSType::TSTypeReference(reference) => {
            let name = reference.type_name.to_string();
            match name.as_str() {
                // TypeScript has one number, and the natives have two. A count — a number of
                // places, of tiles, of seconds — is written `Whole`, which is `number` to the
                // browser and an `Int` to a phone. Without it an Int prop read back as a Double
                // and a loop that counts could not be written in a template at all.
                "Whole" => Type::Int,
                // A design token has a type of its own on every platform and none in TypeScript,
                // where a colour and a word are both a string. Each kind is named, so a colour
                // prop reads back as a colour rather than as a word that lost its token default.
                "Colour" | "Color" => Type::Token {
                    kind: ir::TokenKind::Color,
                },
                "Length" => Type::Token {
                    kind: ir::TokenKind::Dimension,
                },
                "TypeStyle" => Type::Token {
                    kind: ir::TokenKind::Typography,
                },
                "Corner" => Type::Token {
                    kind: ir::TokenKind::Radius,
                },
                "Duration" => Type::Token {
                    kind: ir::TokenKind::Duration,
                },
                "Gradient" => Type::Token {
                    kind: ir::TokenKind::Gradient,
                },
                // `Array<T>` and `ReadonlyArray<T>` are the same list to every platform.
                "Array" | "ReadonlyArray" => {
                    let inner = reference
                        .type_arguments
                        .as_ref()
                        .and_then(|a| a.params.first())
                        .ok_or_else(|| "a list with no element type".to_owned())?;
                    Type::list(lower_type(inner, imports)?)
                }
                _ => {
                    let module = imports
                        .iter()
                        .find(|import| import.name == name)
                        .map_or_else(String::new, |import| import.module.clone());
                    Type::Model { name, module }
                }
            }
        }
        ast::TSType::TSUnionType(union) => {
            let mut cases = Vec::new();
            let mut optional = false;
            // `string | undefined` is how TypeScript says optional without a question mark, so
            // one type beside `undefined` is that type, optional.
            let mut only: Option<Type> = None;
            for member in &union.types {
                match member {
                    ast::TSType::TSLiteralType(literal) => match &literal.literal {
                        ast::TSLiteral::StringLiteral(value) => {
                            cases.push(value.value.as_str().unwrap_or_default().to_owned());
                        }
                        _ => return Err("a union of values Weft cannot name".to_owned()),
                    },
                    ast::TSType::TSUndefinedKeyword(_) | ast::TSType::TSNullKeyword(_) => {
                        optional = true;
                    }
                    other if only.is_none() => only = Some(lower_type(other, imports)?),
                    _ => return Err("a union of types rather than of names".to_owned()),
                }
            }
            match (only, cases.is_empty()) {
                (Some(_), false) => {
                    return Err("a union of names and a type at once".to_owned());
                }
                (Some(ty), true) if optional => Type::optional(ty),
                (Some(_), true) => return Err("a union of one type with nothing".to_owned()),
                (None, true) => return Err("a union with no names in it".to_owned()),
                (None, false) => {
                    let enumeration = Type::Enum { cases };
                    if optional {
                        Type::optional(enumeration)
                    } else {
                        enumeration
                    }
                }
            }
        }
        ast::TSType::TSFunctionType(function) => {
            let mut params = Vec::new();
            for parameter in &function.params.items {
                let annotation = parameter
                    .type_annotation
                    .as_ref()
                    .ok_or_else(|| "a callback with an untyped argument".to_owned())?;
                params.push(lower_type(&annotation.type_annotation, imports)?);
            }
            Type::Callback { params }
        }
        ast::TSType::TSTypeOperatorType(_) | ast::TSType::TSConditionalType(_) => {
            return Err("a type Weft cannot write in Swift and Kotlin".to_owned());
        }
        _ => return Err("a type Weft cannot write in Swift and Kotlin".to_owned()),
    })
}

/// A literal starting value for a piece of state.
fn literal(expression: &ast::Expression, span: Span) -> Option<Expr> {
    Some(match expression {
        // What a value holds before anybody answers. A three-way answer — unanswered, yes, no —
        // is an optional holding nothing, which every platform has.
        ast::Expression::NullLiteral(_) => Expr::Nothing { span },
        // TypeScript has two words for it and teams use both, so both are read. Weft writes the
        // one it writes everywhere else.
        ast::Expression::Identifier(name) if name.name == "undefined" => Expr::Nothing { span },
        ast::Expression::BooleanLiteral(value) => Expr::Bool {
            value: value.value,
            span,
        },
        ast::Expression::StringLiteral(value) => Expr::Text {
            value: value.value.as_str().unwrap_or_default().to_owned(),
            span,
        },
        ast::Expression::NumericLiteral(value) if value.value.fract() == 0.0 =>
        {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "guarded: the value is whole"
            )]
            Expr::Int {
                value: value.value as i64,
                span,
            }
        }
        ast::Expression::NumericLiteral(value) => Expr::Number {
            value: value.value,
            span,
        },
        // A list written out, usually empty.
        ast::Expression::ArrayExpression(array) => Expr::List {
            items: array
                .elements
                .iter()
                .filter_map(|element| element.as_expression())
                .filter_map(|element| literal(element, span))
                .collect(),
            span,
        },
        // Vue takes a list or an object default as a factory, so what the caller gets is what
        // the arrow returns.
        ast::Expression::ArrowFunctionExpression(arrow) if arrow.params.items.is_empty() => {
            let returned = arrow.get_expression()?;
            literal(returned, span)?
        }
        // A default is often a token — `tone: color.accent`. It is written with the same group
        // spelling a template uses, and read back as the same token reference, or the prop comes
        // back with no default at all.
        ast::Expression::StaticMemberExpression(member) => {
            let mut path = vec![member.property.name.as_str().to_owned()];
            let mut current = &member.object;
            loop {
                match current {
                    ast::Expression::StaticMemberExpression(inner) => {
                        path.push(inner.property.name.as_str().to_owned());
                        current = &inner.object;
                    }
                    ast::Expression::Identifier(name) => {
                        path.reverse();
                        let kind = ir::TokenKind::from_prefix(name.name.as_str())?;
                        return Some(Expr::Token {
                            token: ir::TokenRef::new(kind, path.join(".")),
                            span,
                        });
                    }
                    _ => return None,
                }
            }
        }
        _ => return None,
    })
}

fn declared(script: &Script, name: &str) -> bool {
    script.scope.binding(name).is_some()
}

fn duplicate(path: &Path, name: &str, span: Span) -> Diagnostic {
    Diagnostic::error(Code::DuplicateDeclaration)
        .message(format!("`{name}` is declared twice"))
        .at(path, span, "and again here")
        .help("props, events, state and computed values share one namespace")
}

fn statement_span(statement: &ast::Statement) -> oxc_span::Span {
    use oxc_span::GetSpan as _;
    statement.span()
}

fn expression_span(expression: &ast::Expression) -> oxc_span::Span {
    use oxc_span::GetSpan as _;
    expression.span()
}

fn signature_span(signature: &ast::TSSignature) -> oxc_span::Span {
    use oxc_span::GetSpan as _;
    signature.span()
}
