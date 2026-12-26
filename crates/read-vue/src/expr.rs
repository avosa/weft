//! Lowering a TypeScript expression into the Weft expression grammar.
//!
//! Anything outside the grammar is reported by name, with the alternative that would have
//! worked, because every expression Weft accepts has to be writable in Swift and Kotlin too.

use std::collections::BTreeMap;
use std::path::Path;

use diag::{Code, Diagnostic, Span};
use ir::{Action, BinaryOp, Binding, Builtin, Expr, TokenKind, TokenRef, UnaryOp, WidthClass};
use oxc_allocator::Allocator;
use oxc_ast::ast;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// The names a template may read, and where each one comes from.
#[derive(Clone, Debug, Default)]
pub struct Scope {
    names: BTreeMap<String, Binding>,
}

impl Scope {
    /// An empty scope.
    pub fn new() -> Self {
        Self::default()
    }

    /// Declare a name.
    pub fn bind(&mut self, name: impl Into<String>, binding: Binding) {
        self.names.insert(name.into(), binding);
    }

    /// Declare the item and index of a loop, which shadow anything outside it.
    pub fn bind_loop(&mut self, item: &str, index: Option<&str>) {
        self.bind(item, Binding::LoopItem);
        if let Some(index) = index {
            self.bind(index, Binding::LoopIndex);
        }
    }

    /// Where a name comes from, when it is declared.
    pub fn binding(&self, name: &str) -> Option<Binding> {
        self.names.get(name).copied()
    }

    /// Every declared name, for a suggestion.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.names.keys().map(String::as_str)
    }
}

/// Lower one expression written at `span`.
pub fn lower(source: &str, span: Span, scope: &Scope, path: &Path) -> Result<Expr, Diagnostic> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if !parsed.diagnostics.is_empty() {
        let first = parsed.diagnostics.first().map_or_else(
            || "this expression could not be read".to_owned(),
            ToString::to_string,
        );
        return Err(Diagnostic::error(Code::SyntaxError)
            .message(first.lines().next().unwrap_or(&first).to_owned())
            .at(path, span, "here"));
    }

    // A lone string is a directive prologue to a JavaScript parser, and a plain text value to
    // whoever wrote the attribute.
    if let Some(directive) = parsed.program.directives.first()
        && parsed.program.body.is_empty()
    {
        return Ok(Expr::Text {
            value: directive
                .expression
                .value
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            span,
        });
    }

    let statement = parsed.program.body.first().ok_or_else(|| {
        Diagnostic::error(Code::UnsupportedExpression)
            .message("this attribute has no value")
            .at(path, span, "here")
            .help("give it an expression, or remove it")
    })?;
    let ast::Statement::ExpressionStatement(statement) = statement else {
        return Err(unsupported_statement(path, span));
    };

    Lowerer {
        source,
        span,
        scope,
        path,
    }
    .expression(&statement.expression)
}

/// Lower an event handler into the action it takes.
pub fn lower_action(
    source: &str,
    span: Span,
    scope: &Scope,
    path: &Path,
) -> Result<Action, Diagnostic> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if !parsed.diagnostics.is_empty() {
        return Err(Diagnostic::error(Code::SyntaxError)
            .message("this handler could not be read")
            .at(path, span, "here")
            .help("write `emit('like')`, or `expanded = !expanded`"));
    }
    let Some(ast::Statement::ExpressionStatement(statement)) = parsed.program.body.first() else {
        return Err(unsupported_statement(path, span));
    };
    let lowerer = Lowerer {
        source,
        span,
        scope,
        path,
    };

    match &statement.expression {
        // `emit('like')`, with any payload the event declares.
        ast::Expression::CallExpression(call) => {
            let ast::Expression::Identifier(callee) = &call.callee else {
                return Err(lowerer.unsupported("only `emit` may be called in a handler"));
            };
            if callee.name.as_str() != "emit" {
                return Err(lowerer.unsupported(&format!(
                    "`{}` is not something a handler may call",
                    callee.name.as_str()
                )));
            }
            let mut arguments = call.arguments.iter();
            let event = arguments
                .next()
                .and_then(|a| a.as_expression())
                .and_then(|e| match e {
                    ast::Expression::StringLiteral(name) => name.value.as_str().map(str::to_owned),
                    _ => None,
                })
                .ok_or_else(|| {
                    lowerer.unsupported("`emit` takes the event's name as its first argument")
                })?;
            let mut args = Vec::new();
            for argument in arguments {
                let expression = argument
                    .as_expression()
                    .ok_or_else(|| lowerer.unsupported("an event payload is an expression"))?;
                args.push(lowerer.expression(expression)?);
            }
            Ok(Action::Emit { event, args })
        }
        // `expanded = !expanded`, or any other new value for a piece of state.
        ast::Expression::AssignmentExpression(assignment) => {
            let name = assignment
                .left
                .get_identifier_name()
                .map(|name| ToString::to_string(&name))
                .ok_or_else(|| {
                    lowerer.unsupported("a handler assigns to a name, not to a property")
                })?;
            if !matches!(assignment.operator, ast::AssignmentOperator::Assign) {
                return Err(lowerer.unsupported(
                    "a handler gives a piece of state a whole new value, with a plain `=`",
                ));
            }
            if scope.binding(&name) != Some(Binding::State) {
                return Err(Diagnostic::error(Code::PropUndeclared)
                    .message(format!("`{name}` is not a piece of local state"))
                    .at(path, span, "here")
                    .help(format!("declare it with `const {name} = ref(...)`")));
            }
            let value = lowerer.expression(&assignment.right)?;
            // `expanded = !expanded` is the common case, and reads better as a toggle.
            if let Expr::Unary {
                op: UnaryOp::Not,
                operand,
                ..
            } = &value
                && let Expr::Ref {
                    name: inner,
                    path: rest,
                    ..
                } = operand.as_ref()
                && inner == &name
                && rest.is_empty()
            {
                return Ok(Action::ToggleState { name });
            }
            Ok(Action::SetState { name, value })
        }
        _ => Err(lowerer.unsupported(
            "a handler reports an event with `emit`, or gives a piece of state a new value",
        )),
    }
}

/// Read `{ compact: 1, medium: 2 }` into its parts, each with the offset it was written at.
///
/// Returns `None` when the text is not an object literal, which is every ordinary value.
pub fn responsive_object(source: &str) -> Option<Vec<(String, String, usize)>> {
    let trimmed = source.trim();
    let inner = trimmed.strip_prefix('{')?.strip_suffix('}')?;
    let offset = source.find('{')? + 1;
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut start = 0usize;
    let mut pieces: Vec<(usize, &str)> = Vec::new();
    for (i, c) in inner.char_indices() {
        match (quote, c) {
            (Some(open), _) if c == open => quote = None,
            (None, '"' | '\'' | '`') => quote = Some(c),
            (None, '{' | '[' | '(') => depth += 1,
            (None, '}' | ']' | ')') => depth -= 1,
            (None, ',') if depth == 0 => {
                pieces.push((start, &inner[start..i]));
                start = i + 1;
            }
            _ => {}
        }
    }
    pieces.push((start, &inner[start..]));

    for (at, piece) in pieces {
        let (key, value) = piece.split_once(':')?;
        let key = key.trim().trim_matches(['\'', '"']).to_owned();
        if key.is_empty() {
            return None;
        }
        // Only an object whose every key is a width class is a responsive value; anything else
        // is an ordinary object the subset does not take, and is reported as such.
        if key.parse::<WidthClass>().is_err() {
            return None;
        }
        let value_at = at + piece.find(':')? + 1;
        let trimmed_value = value.trim();
        let lead = value.len() - value.trim_start().len();
        parts.push((key, trimmed_value.to_owned(), offset + value_at + lead));
    }
    (!parts.is_empty()).then_some(parts)
}

/// Lower an expression the script reader has already parsed, so a computed value's body goes
/// through exactly the same grammar as a template's.
pub fn lower_parsed(
    expression: &ast::Expression,
    source: &str,
    base: Span,
    scope: &Scope,
    path: &Path,
) -> Result<Expr, Diagnostic> {
    Lowerer {
        source,
        span: base,
        scope,
        path,
    }
    .expression(expression)
}

struct Lowerer<'a> {
    source: &'a str,
    span: Span,
    scope: &'a Scope,
    path: &'a Path,
}

impl Lowerer<'_> {
    /// The span of a sub-expression, placed inside the attribute it was written in.
    fn at(&self, span: oxc_span::Span) -> Span {
        Span::new(self.span.start + span.start, self.span.start + span.end)
    }

    fn unsupported(&self, help: &str) -> Diagnostic {
        Diagnostic::error(Code::UnsupportedExpression)
            .message(format!(
                "`{}` is outside the Weft subset",
                self.source.trim()
            ))
            .at(self.path, self.span, "here")
            .help(help.to_owned())
    }

    /// A literal, which every one of the three languages writes the same way.
    fn literal(&self, expression: &ast::Expression) -> Option<Expr> {
        Some(match expression {
            ast::Expression::BooleanLiteral(value) => Expr::Bool {
                value: value.value,
                span: self.at(value.span),
            },
            ast::Expression::NumericLiteral(value) => {
                let span = self.at(value.span);
                // JavaScript has one number type, so what the author wrote is the only thing that
                // says which they meant: `0` is a whole number and `0.0` is a fractional one. The
                // natives have two types and hold a comparison to them, so the distinction is kept.
                let written_whole = !value.raw.as_ref().is_some_and(|raw| {
                    let raw = raw.as_str();
                    raw.contains('.') || raw.contains('e') || raw.contains('E')
                });
                if written_whole && value.value.fract() == 0.0 && value.value.abs() < 9e15 {
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "guarded: the value is whole and inside the integer range"
                    )]
                    Expr::Int {
                        value: value.value as i64,
                        span,
                    }
                } else {
                    Expr::Number {
                        value: value.value,
                        span,
                    }
                }
            }
            ast::Expression::StringLiteral(value) => Expr::Text {
                value: value.value.as_str().unwrap_or_default().to_owned(),
                span: self.at(value.span),
            },
            ast::Expression::NullLiteral(value) => Expr::Nothing {
                span: self.at(value.span),
            },
            ast::Expression::Identifier(name) if name.name.as_str() == "undefined" => {
                Expr::Nothing {
                    span: self.at(name.span),
                }
            }
            _ => return None,
        })
    }

    fn expression(&self, expression: &ast::Expression) -> Result<Expr, Diagnostic> {
        if let Some(literal) = self.literal(expression) {
            return Ok(literal);
        }
        match expression {
            ast::Expression::Identifier(name) => {
                // `weftSafeTop` is the room the device takes at an edge, which only the platform
                // knows and every platform answers for.
                if let Some(inset) = inset(name.name.as_str(), self.at(name.span)) {
                    return Ok(inset);
                }
                self.reference(name.name.as_str(), self.at(name.span))
            }
            ast::Expression::ParenthesizedExpression(inner) => self.expression(&inner.expression),
            ast::Expression::StaticMemberExpression(member) => self.member(member),
            ast::Expression::ComputedMemberExpression(member) => {
                let list = self.expression(&member.object)?;
                let index = self.expression(&member.expression)?;
                Ok(Expr::Index {
                    list: Box::new(list),
                    index: Box::new(index),
                    span: self.at(member.span),
                })
            }
            ast::Expression::UnaryExpression(unary) => {
                let op = match unary.operator {
                    ast::UnaryOperator::LogicalNot => UnaryOp::Not,
                    ast::UnaryOperator::UnaryNegation => UnaryOp::Negate,
                    _ => {
                        return Err(self.unsupported("the unary operators are `!` and `-`"));
                    }
                };
                let operand = self.expression(&unary.argument)?;
                let span = self.at(unary.span);
                if op == UnaryOp::Negate {
                    return Ok(Expr::negated(operand, span));
                }
                Ok(Expr::Unary {
                    op,
                    operand: Box::new(operand),
                    span,
                })
            }
            ast::Expression::BinaryExpression(binary) => {
                let op = binary_op(binary.operator).ok_or_else(|| {
                    self.unsupported(
                        "the operators are `+ - * / %`, `== != < <= > >=`, `&& ||` and `??`",
                    )
                })?;
                Ok(Expr::compared(
                    op,
                    self.expression(&binary.left)?,
                    self.expression(&binary.right)?,
                    self.at(binary.span),
                ))
            }
            ast::Expression::LogicalExpression(logical) => {
                let op = match logical.operator {
                    ast::LogicalOperator::And => BinaryOp::And,
                    ast::LogicalOperator::Or => BinaryOp::Or,
                    ast::LogicalOperator::Coalesce => BinaryOp::Coalesce,
                };
                Ok(Expr::Binary {
                    op,
                    left: Box::new(self.expression(&logical.left)?),
                    right: Box::new(self.expression(&logical.right)?),
                    span: self.at(logical.span),
                })
            }
            ast::Expression::ConditionalExpression(conditional) => Ok(Expr::Conditional {
                condition: Box::new(self.expression(&conditional.test)?),
                then: Box::new(self.expression(&conditional.consequent)?),
                otherwise: Box::new(self.expression(&conditional.alternate)?),
                span: self.at(conditional.span),
            }),
            ast::Expression::CallExpression(call) => self.call(call),
            ast::Expression::TemplateLiteral(template) => self.template(template),
            ast::Expression::ArrowFunctionExpression(_)
            | ast::Expression::FunctionExpression(_) => Err(self.unsupported(
                "a function in a template has no Swift or Kotlin spelling; move it to a \
                     computed value or a native view model",
            )),
            ast::Expression::ObjectExpression(_) => Err(self.unsupported(
                "an object is only taken as a value per width class, such as \
                 `{ compact: 1, medium: 2 }`",
            )),
            ast::Expression::ArrayExpression(_) => {
                Err(self
                    .unsupported("build the list in a native view model and pass it in as a prop"))
            }
            _ => Err(self.unsupported(
                "the subset is literals, names, properties, indexing, the ten calls, arithmetic, \
                 comparison, logic and the conditional operator",
            )),
        }
    }

    /// A name, with the binding the scope gives it.
    fn reference(&self, name: &str, span: Span) -> Result<Expr, Diagnostic> {
        // A token is written as a group and a name, such as `space.md`, and reaches here only
        // when it has no properties after it.
        if let Some(binding) = self.scope.binding(name) {
            return Ok(Expr::Ref {
                binding,
                name: name.to_owned(),
                path: Vec::new(),
                span,
            });
        }
        if TokenKind::from_prefix(name).is_some() {
            return Err(Diagnostic::error(Code::UnknownToken)
                .message(format!("`{name}` is a token group, not a token"))
                .at(self.path, span, "here")
                .help(format!("name one, such as `{name}.md`")));
        }
        Ok(Expr::Ref {
            binding: Binding::Unresolved,
            name: name.to_owned(),
            path: Vec::new(),
            span,
        })
    }

    /// A property read, which may instead be a token such as `color.surface`.
    fn member(&self, member: &ast::StaticMemberExpression) -> Result<Expr, Diagnostic> {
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
                    let root = name.name.as_str();
                    // A token group with no declared name of its own is a token reference.
                    if self.scope.binding(root).is_none()
                        && let Some(kind) = TokenKind::from_prefix(root)
                    {
                        return Ok(Expr::Token {
                            token: TokenRef::new(kind, path.join(".")),
                            span: self.at(member.span),
                        });
                    }
                    // `props.post` is how a Vue author reaches a prop; the prefix is implicit
                    // everywhere else, so it is dropped here.
                    if root == "props" && !path.is_empty() {
                        let name = path.remove(0);
                        return Ok(property(&name, path, self.scope, self.at(member.span)));
                    }
                    return Ok(property(root, path, self.scope, self.at(member.span)));
                }
                ast::Expression::ParenthesizedExpression(inner) => current = &inner.expression,
                _ => {
                    return Err(self.unsupported(
                        "a property is read from a name, not from a larger expression",
                    ));
                }
            }
        }
    }

    /// `t('key')`, and `t('key', { name: value })` where the phrase names holes.
    fn translation(&self, call: &ast::CallExpression) -> Result<Expr, Diagnostic> {
        let mut arguments = call.arguments.iter();
        let key = arguments
            .next()
            .and_then(oxc_ast::ast::Argument::as_expression)
            .and_then(|argument| match argument {
                ast::Expression::StringLiteral(literal) => {
                    Some(literal.value.as_str().unwrap_or_default().to_owned())
                }
                _ => None,
            })
            .ok_or_else(|| self.unsupported("a translation takes the key as a plain string"))?;

        let mut holes = Vec::new();
        if let Some(ast::Expression::ObjectExpression(object)) = arguments
            .next()
            .and_then(oxc_ast::ast::Argument::as_expression)
        {
            for property in &object.properties {
                let ast::ObjectPropertyKind::ObjectProperty(property) = property else {
                    continue;
                };
                let name = match &property.key {
                    ast::PropertyKey::StaticIdentifier(name) => name.name.as_str().to_owned(),
                    ast::PropertyKey::StringLiteral(name) => {
                        name.value.as_str().unwrap_or_default().to_owned()
                    }
                    _ => continue,
                };
                holes.push((name, self.expression(&property.value)?));
            }
        }
        Ok(Expr::Translation {
            key,
            holes,
            span: self.at(call.span),
        })
    }

    /// One of the calls Weft knows, written as a property or a method.
    fn call(&self, call: &ast::CallExpression) -> Result<Expr, Diagnostic> {
        // `t('key')` is a translated phrase, which every client already carries a `t` for.
        if let ast::Expression::Identifier(name) = &call.callee
            && name.name.as_str() == "t"
        {
            return self.translation(call);
        }
        let ast::Expression::StaticMemberExpression(member) = &call.callee else {
            return Err(self.unsupported(&format!(
                "the calls are {}",
                Builtin::ALL
                    .iter()
                    .map(|b| format!("`{}`", b.name()))
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        };
        let name = member.property.name.as_str();
        let builtin = builtin_of(name).ok_or_else(|| {
            let suggestion = diag::closest(name, Builtin::ALL.iter().map(|b| b.name()));
            let mut diagnostic = Diagnostic::error(Code::UnsupportedExpression)
                .message(format!(
                    "`{name}` is not a call Weft can write on all three platforms"
                ))
                .at(self.path, self.at(member.span), "here");
            diagnostic = match suggestion {
                Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                None => diagnostic
                    .help("move it to a native view model and pass the result in as a prop"),
            };
            diagnostic
        })?;

        let receiver = self.expression(&member.object)?;
        let mut args = Vec::new();
        for argument in &call.arguments {
            let expression = argument
                .as_expression()
                .ok_or_else(|| self.unsupported("an argument is an expression"))?;
            args.push(self.expression(expression)?);
        }
        if args.len() != builtin.arity() {
            return Err(Diagnostic::error(Code::UnsupportedExpression)
                .message(format!(
                    "`{}` takes {} argument{}, and was given {}",
                    builtin.name(),
                    builtin.arity(),
                    if builtin.arity() == 1 { "" } else { "s" },
                    args.len()
                ))
                .at(self.path, self.at(call.span), "here"));
        }
        Ok(Expr::Call {
            builtin,
            receiver: Box::new(receiver),
            args,
            span: self.at(call.span),
        })
    }

    /// A template literal, which joins its pieces with `+`.
    fn template(&self, template: &ast::TemplateLiteral) -> Result<Expr, Diagnostic> {
        let span = self.at(template.span);
        let mut parts: Vec<Expr> = Vec::new();
        for (i, quasi) in template.quasis.iter().enumerate() {
            let text = quasi
                .value
                .cooked
                .as_ref()
                .map_or("", |c| c.as_str().unwrap_or_default());
            if !text.is_empty() {
                parts.push(Expr::Text {
                    value: text.to_owned(),
                    span,
                });
            }
            if let Some(expression) = template.expressions.get(i) {
                parts.push(self.expression(expression)?);
            }
        }
        parts
            .into_iter()
            .reduce(|left, right| Expr::Binary {
                op: BinaryOp::Add,
                left: Box::new(left),
                right: Box::new(right),
                span,
            })
            .ok_or_else(|| self.unsupported("this text is empty"))
    }
}

/// A property read, or one of the calls written as a property.
///
/// `items.count` is the count call, not a property called `count`. Every reader applies the same
/// rule, which is what lets the same component in three languages produce the same IR.
fn property(root: &str, mut path: Vec<String>, scope: &Scope, span: Span) -> Expr {
    let binding = |name: &str| scope.binding(name).unwrap_or(Binding::Unresolved);
    if let Some(last) = path.last()
        && let Some(builtin) = builtin_of(last).filter(|builtin| builtin.arity() == 0)
    {
        path.pop();
        return Expr::Call {
            builtin,
            receiver: Box::new(Expr::Ref {
                binding: binding(root),
                name: root.to_owned(),
                path,
                span,
            }),
            args: Vec::new(),
            span,
        };
    }
    Expr::Ref {
        binding: binding(root),
        name: root.to_owned(),
        path,
        span,
    }
}

fn binary_op(operator: ast::BinaryOperator) -> Option<BinaryOp> {
    Some(match operator {
        ast::BinaryOperator::Addition => BinaryOp::Add,
        ast::BinaryOperator::Subtraction => BinaryOp::Subtract,
        ast::BinaryOperator::Multiplication => BinaryOp::Multiply,
        ast::BinaryOperator::Division => BinaryOp::Divide,
        ast::BinaryOperator::Remainder => BinaryOp::Remainder,
        // Weft has one equality, because Swift and Kotlin have one.
        ast::BinaryOperator::StrictEquality | ast::BinaryOperator::Equality => BinaryOp::Equal,
        ast::BinaryOperator::StrictInequality | ast::BinaryOperator::Inequality => {
            BinaryOp::NotEqual
        }
        ast::BinaryOperator::LessThan => BinaryOp::Less,
        ast::BinaryOperator::LessEqualThan => BinaryOp::LessOrEqual,
        ast::BinaryOperator::GreaterThan => BinaryOp::Greater,
        ast::BinaryOperator::GreaterEqualThan => BinaryOp::GreaterOrEqual,
        _ => return None,
    })
}

fn unsupported_statement(path: &Path, span: Span) -> Diagnostic {
    Diagnostic::error(Code::UnsupportedStatement)
        .message("this is a statement, and an attribute takes an expression")
        .at(path, span, "here")
        .help("remove the semicolon, or move the work to a computed value")
}

/// `weftSafeTop` and `weftSafeBottom`: the room the device itself takes at an edge.
fn inset(name: &str, span: Span) -> Option<Expr> {
    // Whether somebody asked for less movement is the other thing only the platform knows, and it
    // is read by the same name on every platform.
    if name == "weftStillPreferred" {
        return Some(Expr::StillPreferred { span });
    }
    let edge = match name.strip_prefix("weftSafe")? {
        "Top" => "top",
        "Bottom" => "bottom",
        _ => return None,
    };
    Some(Expr::Inset {
        edge: edge.to_owned(),
        span,
    })
}

/// A call Weft knows, by the name JavaScript gives it as well as by Weft's own.
///
/// Weft names a call once and each language spells it its own way: a count is `.count` in Swift,
/// `.size` in Kotlin and `.length` here. A reader that knew only Weft's own spelling could not
/// read what this emitter writes, which is the one thing every reader has to be able to do.
fn builtin_of(name: &str) -> Option<Builtin> {
    Some(match name {
        "length" => Builtin::Count,
        "toUpperCase" => Builtin::Uppercase,
        "toLowerCase" => Builtin::Lowercase,
        "includes" => Builtin::Contains,
        other => return Builtin::from_name(other),
    })
}
