//! The check pass: the subset, the names, accessibility and the width rules.
//!
//! Every rule here is one a reader cannot see on its own, because it needs the whole component:
//! which names are declared, what sits inside what, and whether anything adapts to width.

use std::path::Path;

use diag::{Code, Diagnostic, Span};
use ir::{
    Action, BinaryOp, Binding, Builtin, Component, Element, ElementKind, Expr, Node, Primitive,
    TextPart, Value, Width,
};

use crate::adapter::Adapters;

/// The widest a fixed width may be before it stops adapting.
const COMPACT_LIMIT: f64 = 360.0;

/// Check `component`, resolving every binding in place.
pub fn check(
    component: &mut Component,
    adapters: &Adapters,
    siblings: &[Component],
) -> Vec<Diagnostic> {
    let mut checker = Checker {
        path: component.source.clone(),
        declared: component
            .declared_names()
            .into_iter()
            .map(ToOwned::to_owned)
            .collect(),
        kinds: component
            .props
            .iter()
            .map(|p| (p.name.clone(), Binding::Prop))
            .chain(
                component
                    .state
                    .iter()
                    .map(|s| (s.name.clone(), Binding::State)),
            )
            .chain(
                component
                    .computed
                    .iter()
                    .map(|c| (c.name.clone(), Binding::Computed)),
            )
            .collect(),
        enums: enum_names(component),
        types: declared_types(component),
        adapters,
        siblings,
        diagnostics: Vec::new(),
    };

    checker.check_state(component);
    // A derived value's own expression is checked too: it is where the arithmetic lives, and a
    // mixed one there reaches every platform exactly as a mixed one in the tree would.
    for computed in &component.computed {
        checker.check_number_comparisons(&computed.expr);
    }
    give_computed_types(component);
    say_adapter_defaults(&mut component.body, adapters);
    checker.resolve_tree(&mut component.body, &mut Vec::new());
    checker.check_tree(&component.body, None);
    checker.check_adaptive(component);
    checker.check_twin(component);
    checker.diagnostics
}

/// The shape of a component's tree, with every name and every value taken out.
///
/// What is left is the arrangement itself: which elements, nested how, with what said around each.
/// Two components whose shapes match draw the same thing under two names — the one duplicate no
/// check on names can ever see, because the whole point of it is that the names differ.
fn shape_of(component: &Component) -> String {
    let mut out = String::new();
    shape_node(&component.body, &mut out);
    out
}

fn shape_node(node: &Node, out: &mut String) {
    match node {
        Node::Text { parts, .. } => {
            out.push('t');
            out.push_str(&parts.len().to_string());
        }
        Node::Conditional {
            branches, fallback, ..
        } => {
            out.push_str("?(");
            for branch in branches {
                shape_node(&branch.body, out);
                out.push('|');
            }
            if let Some(fallback) = fallback {
                shape_node(fallback, out);
            }
            out.push(')');
        }
        Node::Each { body, .. } => {
            out.push_str("*(");
            shape_node(body, out);
            out.push(')');
        }
        // A component that is a different structure per width class is already saying its shape
        // depends on the room it has, which is not something two of them share by accident.
        Node::Adaptive { .. } => out.push('~'),
        // Nothing of its own: children with no element around them.
        Node::Fragment { children, .. } => {
            for child in children {
                shape_node(child, out);
            }
        }
        Node::Element { element } => {
            out.push('<');
            match &element.kind {
                ElementKind::Component { name } | ElementKind::Extern { name } => {
                    out.push_str(name);
                }
                // Which primitive, not merely that it is one: a column of a mark and a word and a
                // row of the same two are different arrangements, and so are a picture and a line
                // of text.
                ElementKind::Primitive { primitive } => {
                    use std::fmt::Write as _;
                    let _ = write!(out, "{primitive:?}");
                }
            }
            // Only what is chosen from a fixed set. Which way a stack runs is not decoration on
            // an arrangement, it is the arrangement — a row of a mark and a figure and a column of
            // the same two are two different things, and taking the axis out made them one.
            //
            // Everything else said around an element is tuning: a padding, a width, an opacity. A
            // twin with one extra `.frame` on it is still a twin, and counting that modifier would
            // have let exactly that one through.
            // Only what decides the shape rather than the look. A column is already a different
            // primitive from a row, so nothing else here is structure: a weight, a type style and
            // a padding are tuning, and a twin wearing one extra of them is still a twin.
            let mut said: Vec<String> = element
                .attributes
                .iter()
                .filter(|attribute| matches!(attribute.name.as_str(), "fit" | "anchor" | "columns"))
                .map(|attribute| match attribute.value.base() {
                    Some(Value::Keyword { keyword }) => format!("{}={keyword}", attribute.name),
                    _ => attribute.name.clone(),
                })
                .collect();
            said.sort_unstable();
            for name in said {
                out.push(' ');
                out.push_str(&name);
            }
            if !element.handlers.is_empty() {
                out.push_str(" @");
            }
            out.push('{');
            for child in &element.children {
                shape_node(child, out);
            }
            out.push_str("}>");
        }
    }
}

struct Checker<'a> {
    path: std::path::PathBuf,
    declared: Vec<String>,
    kinds: Vec<(String, Binding)>,
    /// The fixed set of names each enum-typed prop or piece of state can hold.
    enums: Vec<(String, Vec<String>)>,
    /// What every prop and piece of state holds, so a rule can ask what a list is a list of.
    types: Vec<(String, ir::Type)>,
    adapters: &'a Adapters,
    /// Every other component the project holds, which this one may use.
    siblings: &'a [Component],
    diagnostics: Vec<Diagnostic>,
}

impl Checker<'_> {
    fn path(&self) -> &Path {
        &self.path
    }

    /// Local state holds a scalar on every platform, so a list or a model is refused here.
    fn check_state(&mut self, component: &Component) {
        for state in &component.state {
            if !state.ty.is_state_safe() {
                self.diagnostics.push(
                    Diagnostic::error(Code::StateTypeUnsupported)
                        .message(format!("`{}` holds {}", state.name, state.ty.written()))
                        .at(self.path(), state.span, "here")
                        .help(
                            "local state is text, a number, a boolean or one of a fixed set of \
                             names; keep anything larger in a native view model",
                        ),
                );
            }
        }
    }

    /// Resolve every reference in the tree, carrying loop bindings down into each loop's body.
    fn resolve_tree(&mut self, node: &mut Node, loops: &mut Vec<(String, Option<String>)>) {
        match node {
            Node::Each {
                item,
                index,
                list,
                key,
                body,
                ..
            } => {
                self.resolve_expr(list, loops);
                loops.push((item.clone(), index.clone()));
                self.resolve_expr(key, loops);
                self.resolve_tree(body, loops);
                loops.pop();
            }
            Node::Element { element } => {
                for attribute in &mut element.attributes {
                    let classes: Vec<ir::WidthClass> = attribute.value.classes().collect();
                    for class in classes {
                        if let Some(Value::Expr { expr }) = attribute.value.at(class) {
                            let mut expr = expr.clone();
                            self.resolve_expr(&mut expr, loops);
                            attribute.value.insert(class, Value::Expr { expr });
                        }
                    }
                }
                for handler in &mut element.handlers {
                    match &mut handler.action {
                        Action::Emit { args, .. } => {
                            for arg in args.iter_mut() {
                                self.resolve_expr(arg, loops);
                            }
                        }
                        Action::SetState { value, .. } => self.resolve_expr(value, loops),
                        Action::ToggleState { .. } => {}
                    }
                }
                for value in [&mut element.a11y.label, &mut element.a11y.hint]
                    .into_iter()
                    .flatten()
                {
                    if let Value::Expr { expr } = value {
                        self.resolve_expr(expr, loops);
                    }
                }
                for child in &mut element.children {
                    self.resolve_tree(child, loops);
                }
            }
            Node::Text { parts, .. } => {
                for part in parts {
                    if let TextPart::Interpolation { expr } = part {
                        self.resolve_expr(expr, loops);
                    }
                }
            }
            Node::Conditional {
                branches, fallback, ..
            } => {
                for branch in branches.iter_mut() {
                    self.resolve_expr(&mut branch.condition, loops);
                    self.resolve_tree(&mut branch.body, loops);
                }
                if let Some(fallback) = fallback {
                    self.resolve_tree(fallback, loops);
                }
            }
            Node::Adaptive { arms, .. } => {
                let classes: Vec<ir::WidthClass> = arms.classes().collect();
                for class in classes {
                    if let Some(body) = arms.at(class) {
                        let mut body = body.clone();
                        self.resolve_tree(&mut body, loops);
                        arms.insert(class, body);
                    }
                }
            }
            Node::Fragment { children, .. } => {
                for child in children {
                    self.resolve_tree(child, loops);
                }
            }
        }
    }

    /// Give every reference its binding, reporting a name nothing declares.
    fn resolve_expr(&mut self, expr: &mut Expr, loops: &[(String, Option<String>)]) {
        let mut unknown: Vec<(String, Span)> = Vec::new();
        let kinds = self.kinds.clone();
        expr.visit_mut(&mut |inner| {
            let Expr::Ref {
                binding,
                name,
                span,
                ..
            } = inner
            else {
                return;
            };
            if *binding != Binding::Unresolved {
                return;
            }
            // A loop's own names shadow everything outside it.
            if let Some((item, index)) = loops
                .iter()
                .rev()
                .find(|(item, index)| item == name || index.as_deref() == Some(name.as_str()))
            {
                *binding = if item == name {
                    Binding::LoopItem
                } else {
                    Binding::LoopIndex
                };
                let _ = index;
                return;
            }
            match kinds.iter().find(|(declared, _)| declared == name) {
                Some((_, found)) => *binding = *found,
                None => unknown.push((name.clone(), *span)),
            }
        });

        self.check_enum_comparisons(expr);
        self.check_number_comparisons(expr);
        self.check_duration_arithmetic(expr);

        for (name, span) in unknown {
            let mut candidates: Vec<&str> = self.declared.iter().map(String::as_str).collect();
            for (item, index) in loops {
                candidates.push(item);
                if let Some(index) = index {
                    candidates.push(index);
                }
            }
            let mut diagnostic = Diagnostic::error(Code::PropUndeclared)
                .message(format!("nothing in this component declares `{name}`"))
                .at(self.path(), span, "read here");
            diagnostic = match diag::closest(&name, candidates) {
                Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                None => diagnostic.help(
                    "declare it with `defineProps`, `ref` or `computed`, or bind it in a `v-for`",
                ),
            };
            self.diagnostics.push(diagnostic);
        }
    }

    /// A value of a fixed set of names can only equal one of them.
    ///
    /// Comparing it with anything else is a comparison that is always false on every platform, and
    /// a typo in a case is the usual way one is written.
    fn check_enum_comparisons(&mut self, expr: &Expr) {
        if self.enums.is_empty() {
            return;
        }
        let mut wrong: Vec<(String, String, Vec<String>, Span)> = Vec::new();
        expr.visit(&mut |inner| {
            let Expr::Binary {
                op, left, right, ..
            } = inner
            else {
                return;
            };
            if !matches!(op, BinaryOp::Equal | BinaryOp::NotEqual) {
                return;
            }
            // Either side may be the name, and either may be the value.
            for (name, value) in [(left, right), (right, left)] {
                let Expr::Ref { name, path, .. } = name.as_ref() else {
                    continue;
                };
                if !path.is_empty() {
                    continue;
                }
                let Some((_, cases)) = self.enums.iter().find(|(known, _)| known == name) else {
                    continue;
                };
                let Expr::Text { value, span } = value.as_ref() else {
                    continue;
                };
                if cases.iter().any(|case| case == value) {
                    continue;
                }
                wrong.push((name.clone(), value.clone(), cases.clone(), *span));
            }
        });

        for (name, value, cases, span) in wrong {
            let mut diagnostic = Diagnostic::error(Code::EnumCaseUnknown)
                .message(format!("`{name}` is never `{value}`"))
                .at(self.path(), span, "compared here");
            diagnostic = match diag::closest(&value, cases.iter().map(String::as_str)) {
                Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                None => diagnostic.help(format!("it holds {}", cases.join(" or "))),
            };
            self.diagnostics.push(diagnostic);
        }
    }

    /// A length of time with arithmetic done to it.
    ///
    /// A duration reaches each platform as that platform's own kind of value — seconds on iOS,
    /// whole milliseconds on Android, a custom property on the web — and only two of the three can
    /// be multiplied. On the web the result is a string times a number, which is nothing at all,
    /// and only the web would ever show it.
    fn check_duration_arithmetic(&mut self, expr: &Expr) {
        let mut wrong: Vec<(String, Span)> = Vec::new();
        expr.visit(&mut |inner| {
            let Expr::Binary {
                op, left, right, ..
            } = inner
            else {
                return;
            };
            // A comparison of two lengths of time is a question, not a new length, and every
            // platform can answer it.
            if op.is_comparison() || op.is_logical() {
                return;
            }
            for side in [left, right] {
                if let Expr::Token { token, span } = side.as_ref()
                    && token.kind == ir::TokenKind::Duration
                {
                    wrong.push((token.name.clone(), *span));
                }
            }
        });

        for (token, span) in wrong {
            self.diagnostics.push(
                Diagnostic::error(Code::DurationArithmetic)
                    .message(format!("`{token}` is a length of time, worked out here"))
                    .at(self.path(), span, "used in arithmetic")
                    .help("name the value you want in the token set instead"),
            );
        }
    }

    /// A fractional value and a whole one in the same expression.
    ///
    /// Swift widens a literal where it can and refuses two named values of different kinds; Kotlin
    /// refuses both. Weft picks neither platform's rule: the expression is asked to say which
    /// number it means, because a conversion invented here is a conversion nobody wrote.
    fn check_number_comparisons(&mut self, expr: &Expr) {
        let mut wrong: Vec<(String, String, Span)> = Vec::new();
        expr.visit(&mut |inner| {
            let Expr::Binary {
                left, right, span, ..
            } = inner
            else {
                return;
            };
            let (left, right) = (self.number_kind(left), self.number_kind(right));
            if let (Some(one), Some(other)) = (left, right)
                && one.0 != other.0
            {
                let (fractional, whole) = if one.0 == Kind::Fractional {
                    (one.1, other.1)
                } else {
                    (other.1, one.1)
                };
                wrong.push((fractional, whole, *span));
            }
        });

        for (fractional, whole, span) in wrong {
            self.diagnostics.push(
                Diagnostic::error(Code::WholeAgainstFractional)
                    .message(format!(
                        "`{fractional}` holds a fractional value and `{whole}` holds a whole one"
                    ))
                    .at(self.path(), span, "written here")
                    .help(
                        "give both the same kind of number: write a whole literal with its point, \
                         or declare the value as the kind it is used as",
                    ),
            );
        }
    }

    /// Which kind of number an expression is, where that can be known, and how to name it.
    ///
    /// Only what is certain: a literal, or a value whose type the component declared. Anything
    /// else — a call, a token, a conditional — is left alone rather than guessed at.
    fn number_kind(&self, expr: &Expr) -> Option<(Kind, String)> {
        match expr {
            Expr::Int { value, .. } => Some((Kind::Whole, value.to_string())),
            Expr::Number { value, .. } => Some((Kind::Fractional, value.to_string())),
            // A collection's length is a whole number on every platform.
            Expr::Call {
                builtin: Builtin::Count,
                receiver,
                ..
            } => Some((
                Kind::Whole,
                match receiver.as_ref() {
                    Expr::Ref { name, .. } => format!("{name}.count"),
                    _ => "a count".to_owned(),
                },
            )),
            Expr::Ref { name, path, .. } if path.is_empty() => self
                .types
                .iter()
                .find(|(known, _)| known == name)
                .and_then(|(_, ty)| match ty {
                    ir::Type::Int => Some((Kind::Whole, name.clone())),
                    ir::Type::Number => Some((Kind::Fractional, name.clone())),
                    _ => None,
                }),
            _ => None,
        }
    }

    /// A property whose value is a name holds one from a fixed set.
    ///
    /// Each platform writes the name as a member of its own enumeration, so a name outside the set
    /// compiles into a member that does not exist: the native compiler catches it, in generated
    /// code nobody wrote, a long way from the line that caused it. It is caught here instead.
    fn check_keywords(&mut self, element: &Element) {
        for attribute in &element.attributes {
            let Some(allowed) = keywords_for(&attribute.name) else {
                continue;
            };
            for (_, value) in attribute.value.entries() {
                let Value::Keyword { keyword } = value else {
                    continue;
                };
                let plain = keyword.to_lowercase().replace(['-', '_'], "");
                if allowed
                    .iter()
                    .any(|known| known.to_lowercase().replace(['-', '_'], "") == plain)
                {
                    continue;
                }
                let mut diagnostic = Diagnostic::error(Code::KeywordUnknown)
                    .message(format!("`{}` does not hold `{keyword}`", attribute.name))
                    .at(self.path(), attribute.span, "written here");
                diagnostic = match diag::closest(keyword, allowed.iter().copied()) {
                    Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                    None => diagnostic.help(format!("it holds {}", allowed.join(", "))),
                };
                self.diagnostics.push(diagnostic);
            }
        }
    }

    /// Walk the tree, checking what sits inside what.
    fn check_tree(&mut self, node: &Node, parent: Option<Primitive>) {
        match node {
            Node::Element { element } => {
                self.check_element(element, parent);
                let own = element.kind.primitive();
                for child in &element.children {
                    self.check_tree(child, own);
                }
            }
            Node::Text { parts, .. } => {
                if !matches!(parent, Some(Primitive::Text)) {
                    let written: String = parts
                        .iter()
                        .map(|part| match part {
                            TextPart::Literal { text } => text.clone(),
                            TextPart::Interpolation { .. } => "…".to_owned(),
                        })
                        .collect();
                    self.diagnostics.push(
                        Diagnostic::error(Code::TextOutsideText)
                            .message(format!("`{}` is not inside a `Text`", written.trim()))
                            .at(self.path(), node.span(), "written here")
                            .help("wrap it in `<Text>`"),
                    );
                }
            }
            Node::Each {
                body, key, list, ..
            } => {
                self.check_key(key, list, node.span());
                self.check_tree(body, parent);
            }
            Node::Conditional {
                branches, fallback, ..
            } => {
                for branch in branches {
                    self.check_tree(&branch.body, parent);
                }
                if let Some(fallback) = fallback {
                    self.check_tree(fallback, parent);
                }
            }
            Node::Adaptive { arms, .. } => {
                for (_, body) in arms.entries() {
                    self.check_tree(body, parent);
                }
            }
            Node::Fragment { children, .. } => {
                for child in children {
                    self.check_tree(child, parent);
                }
            }
        }
    }

    /// Every item of a loop needs something that identifies it, so a lazy container recycles.
    ///
    /// Two exceptions: a list of text, because one word is its own name, and a run of numbers,
    /// because a position is already what identifies the thing drawn at it. In both, keying by
    /// the item is keying by something of its own.
    fn check_key(&mut self, key: &Expr, list: &Expr, span: Span) {
        let text_items = matches!(
            type_of(list, &self.types),
            Some(ir::Type::List { of }) if *of == ir::Type::Text
        );
        let counted = matches!(list, Expr::Range { .. });
        if !text_items && !counted && matches!(key, Expr::Ref { path, .. } if path.is_empty()) {
            self.diagnostics.push(
                Diagnostic::warning(Code::UnsupportedExpression)
                    .message("this loop has no key of its own")
                    .at(self.path(), span, "here")
                    .help(
                        "key each item by something of its own, such as an id, so every \
                         platform's lazy container keeps the right item when the list changes",
                    ),
            );
        }
    }

    /// Hold a use of another component to that component's own contract.
    ///
    /// The props a component declares are what every target writes its call from, so a name that
    /// is not one of them, or a required one that is missing, is a build failure on all three
    /// rather than something to discover per platform.
    fn check_use_of(&mut self, sibling: &Component, element: &Element) {
        // What is said around an element rides on any element, a component as much as a primitive:
        // where it is drawn is the caller's to say, and only what it holds is its own. The list of
        // those lives in the IR, and a second shorter one here meant a panel could not pad its own
        // head.
        for attribute in &element.attributes {
            if ir::placement(&attribute.name) || attribute.name == "key" {
                continue;
            }
            if sibling.prop(&attribute.name).is_some() {
                continue;
            }
            let names: Vec<&str> = sibling.props.iter().map(|p| p.name.as_str()).collect();
            let mut diagnostic = Diagnostic::error(Code::ComponentPropUnknown)
                .message(format!(
                    "`{}` takes no prop called `{}`",
                    sibling.name, attribute.name
                ))
                .at(self.path(), attribute.span, "given here");
            diagnostic = match diag::closest(&attribute.name, names.iter().copied()) {
                Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                None if names.is_empty() => {
                    diagnostic.help(format!("`{}` declares no props", sibling.name))
                }
                None => diagnostic.help(format!("it declares {}", names.join(", "))),
            };
            self.diagnostics.push(diagnostic);
        }

        for prop in &sibling.props {
            if prop.is_optional() || element.attribute(&prop.name).is_some() {
                continue;
            }
            self.diagnostics.push(
                Diagnostic::error(Code::ComponentPropMissing)
                    .message(format!(
                        "`{}` needs `{}`, which is not given here",
                        sibling.name, prop.name
                    ))
                    .at(self.path(), element.span, "used here")
                    .help(format!(
                        "pass `:{}=\"…\"`, or give the prop a default where it is declared",
                        prop.name
                    )),
            );
        }

        for handler in &element.handlers {
            if sibling.event(&handler.event).is_some() {
                continue;
            }
            let names: Vec<&str> = sibling.events.iter().map(|e| e.name.as_str()).collect();
            let mut diagnostic = Diagnostic::error(Code::ComponentEventUnknown)
                .message(format!(
                    "`{}` reports no event called `{}`",
                    sibling.name, handler.event
                ))
                .at(self.path(), handler.span, "listened for here");
            diagnostic = match diag::closest(&handler.event, names.iter().copied()) {
                Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                None if names.is_empty() => {
                    diagnostic.help(format!("`{}` reports no events", sibling.name))
                }
                None => diagnostic.help(format!("it reports {}", names.join(", "))),
            };
            self.diagnostics.push(diagnostic);
        }
    }

    /// Check one element: what it is, what it takes, and what it tells a screen reader.
    /// What an adapter takes, where its declaration says.
    ///
    /// Weft cannot read a hand-written signature, so an adapter that declares nothing is taken at
    /// its word. One that says what it takes has what it is handed checked against that, rather
    /// than producing a call the platform's own compiler then refuses.
    fn check_adapter_arguments(&mut self, name: &str, element: &Element) {
        if self.siblings.iter().any(|sibling| sibling.name == *name) {
            return;
        }
        let Some(adapter) = self.adapters.get(name) else {
            return;
        };
        if adapter.takes.is_empty() {
            return;
        }
        let takes = adapter.argument_names();
        for attribute in &element.attributes {
            if ir::placement(&attribute.name) || takes.contains(&attribute.name) {
                continue;
            }
            let diagnostic = Diagnostic::error(Code::AdapterArgumentUnknown)
                .message(format!(
                    "`{name}` is not given `{}` by anything that declares it",
                    attribute.name
                ))
                .at(self.path(), attribute.span, "handed here");
            let diagnostic = match diag::closest(&attribute.name, takes.iter().map(String::as_str))
            {
                Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                None => diagnostic.help(format!(
                    "`{name}` takes {}; say the rest around it, in a box of its own",
                    takes.join(", ")
                )),
            };
            self.diagnostics.push(diagnostic);
        }
    }

    fn check_element(&mut self, element: &Element, parent: Option<Primitive>) {
        self.check_keywords(element);
        self.check_disabled(element);
        self.check_one_size(element);
        match &element.kind {
            ElementKind::Component { name } if name != "template" => {
                // A name is either another component in the project or an adapter the app writes.
                let sibling = self.siblings.iter().find(|sibling| sibling.name == *name);
                if let Some(sibling) = sibling {
                    self.check_use_of(sibling, element);
                }
                self.check_adapter_arguments(name, element);
                if sibling.is_none() && !self.adapters.contains(name) {
                    let known: Vec<&str> = self
                        .adapters
                        .names()
                        .chain(self.siblings.iter().map(|one| one.name.as_str()))
                        .collect();
                    let mut diagnostic = Diagnostic::error(Code::UnknownComponent)
                        .message(format!("nothing declares a component called `{name}`"))
                        .at(self.path(), element.span, "used here");
                    diagnostic = match diag::closest(name, known.iter().copied()) {
                        Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                        None => diagnostic.help(
                            "write it as another component in this project, or register it in \
                             `weft/adapters` naming what it becomes on each platform",
                        ),
                    };
                    self.diagnostics.push(diagnostic);
                }
            }
            ElementKind::Extern { name }
                if !self
                    .adapters
                    .get(name)
                    .is_some_and(crate::adapter::Adapter::is_extern) =>
            {
                self.diagnostics.push(
                    Diagnostic::error(Code::ExternUnimplemented)
                        .message(format!(
                            "`{name}` is used as an extern and declared as none"
                        ))
                        .at(self.path(), element.span, "used here")
                        .help(format!(
                            "declare it with `kind = \"extern\"` in an adapter file, and write \
                             `{name}` by hand on each platform"
                        )),
                );
            }
            _ => {}
        }

        let Some(primitive) = element.kind.primitive() else {
            return;
        };

        if !primitive.takes_children() && !element.children.is_empty() {
            self.diagnostics.push(
                Diagnostic::error(Code::UnsupportedChildren)
                    .message(format!("`{}` draws nothing inside it", primitive.name()))
                    .at(self.path(), element.span, "given children here")
                    .help(match primitive {
                        Primitive::Image => "put a label on it with `a11y-label`",
                        Primitive::Spacer => "a spacer is empty space; put the content beside it",
                        Primitive::Progress => {
                            "a waiting mark draws itself; put the content beside it"
                        }
                        _ => "a divider is a rule; put the content beside it",
                    }),
            );
        }

        if primitive == Primitive::Text {
            for child in &element.children {
                if let Node::Element { element: inner } = child
                    && inner.kind.primitive().is_some_and(|p| p != Primitive::Text)
                {
                    self.diagnostics.push(
                        Diagnostic::error(Code::UnsupportedChildren)
                            .message(format!(
                                "`Text` holds text, and `{}` is a view",
                                inner.kind.name()
                            ))
                            .at(self.path(), inner.span, "written here")
                            .help("put the view beside the text, inside an `HStack`"),
                    );
                }
            }
        }

        self.check_accessibility(element, primitive);
        self.check_width(element);
        let _ = parent;
    }

    /// A control with no text of its own needs a label, and an image is described or hidden.
    /// Whether another component in the project already draws this arrangement.
    ///
    /// A name can only ever catch one name meaning two things. This catches the other direction:
    /// two names meaning one thing, found by the shape of what each draws rather than by what
    /// either is called — which is the only way to find it, because the names differing is the
    /// whole of the problem.
    ///
    /// A shape too small to be worth sharing says nothing: two components that each draw one piece
    /// of text are not a duplicate, they are two labels.
    fn check_twin(&mut self, component: &Component) {
        const ENOUGH: usize = 3;
        let mine = shape_of(component);
        if mine.matches('<').count() < ENOUGH {
            return;
        }
        // A line above the component takes the author's word that the likeness is a coincidence.
        if component
            .doc
            .as_deref()
            .is_some_and(|doc| doc.contains("twin of "))
        {
            return;
        }
        let Some(twin) = self
            .siblings
            .iter()
            .find(|sibling| sibling.name != component.name && shape_of(sibling) == mine)
        else {
            return;
        };
        self.diagnostics.push(
            Diagnostic::warning(Code::SameArrangementTwice)
                .message(format!(
                    "`{}` draws the same arrangement as `{}`",
                    component.name, twin.name
                ))
                .at(self.path(), component.body.span(), "this tree")
                .help(format!(
                    "draw `{}` instead, widening it with a property if this use differs",
                    twin.name
                )),
        );
    }

    /// Unreachable is said on the thing that answers, not around it.
    ///
    /// Every platform disables a control differently, and only one of the three passes it down to
    /// what it holds, so the same line on a container would draw three different screens. Weft
    /// refuses it there instead.
    /// One element says how wide, and how tall, once each. Two frames on one element are one
    /// inside the other in `SwiftUI`, a duplicate key the browser throws away, and whichever came
    /// first on Android.
    fn check_one_size(&mut self, element: &Element) {
        for (axis, said_as) in [("width", "wide"), ("height", "tall")] {
            let said: Vec<&ir::Attribute> = element
                .attributes
                .iter()
                .filter(|attribute| attribute.name == axis)
                .collect();
            if said.len() < 2 {
                continue;
            }
            self.diagnostics.push(
                Diagnostic::error(Code::SizeSaidTwice)
                    .message(format!("this element says how {said_as} it is twice"))
                    .at(self.path(), said[1].span, "written here")
                    .help(
                        "say the inner size on the thing itself and the outer one on a box around \
                         it, which is what two frames mean",
                    ),
            );
        }
    }

    fn check_disabled(&mut self, element: &Element) {
        let Some(disabled) = element.attribute("disabled") else {
            return;
        };
        if element.handler("tap").is_some() {
            return;
        }
        self.diagnostics.push(
            Diagnostic::error(Code::DisabledWithoutTap)
                .message("`disabled` is said on something that answers a tap")
                .at(self.path(), disabled.span, "written here")
                .help("move it to the element carrying the tap, or dim the group with `opacity`"),
        );
    }

    fn check_accessibility(&mut self, element: &Element, primitive: Primitive) {
        if primitive.is_interactive()
            && element.a11y.label.is_none()
            && !holds_text(&element.children)
        {
            self.diagnostics.push(
                Diagnostic::error(Code::MissingAccessibilityLabel)
                    .message(format!(
                        "this `{}` has nothing to announce",
                        primitive.name()
                    ))
                    .at(self.path(), element.span, "here")
                    .help("add `a11y-label=\"...\"`, or put a `Text` inside it"),
            );
        }
        if primitive == Primitive::Image && element.a11y.label.is_none() && !element.a11y.hidden {
            self.diagnostics.push(
                Diagnostic::error(Code::DecorativeImageUnmarked)
                    .message("this image is neither described nor marked decorative")
                    .at(self.path(), element.span, "here")
                    .help("add `a11y-label=\"...\"`, or `a11y-hidden` when it is decoration"),
            );
        }
    }

    /// A fixed width wider than a phone cannot adapt, and a touch target has a floor.
    fn check_width(&mut self, element: &Element) {
        let Some(attribute) = element.attribute("width") else {
            return;
        };
        for (class, value) in attribute.value.entries() {
            let Value::Width { width } = value else {
                continue;
            };
            let Width::Fixed { value } = width else {
                continue;
            };
            if *value > COMPACT_LIMIT {
                self.diagnostics.push(
                    Diagnostic::error(Code::FixedWidthAboveCompact)
                        .message(format!(
                            "`{}` is fixed at {value}, wider than a phone",
                            element.kind.name()
                        ))
                        .at(self.path(), attribute.span, "fixed here")
                        .help(
                            "use `fill`, `max(600)`, or a dimension token, so the component \
                             adapts above the compact class",
                        )
                        .with_note(format!("written for the {class} class")),
                );
            }
        }
    }

    /// A collection that draws the same from a phone to a monitor is usually an oversight.
    fn check_adaptive(&mut self, component: &Component) {
        if component.needs_adaptive_confirmation() {
            self.diagnostics.push(
                Diagnostic::warning(Code::PhoneOnlyComponent)
                    .message(format!(
                        "`{}` holds a collection and draws the same at every width",
                        component.name
                    ))
                    .at(self.path(), component.body.span(), "here")
                    .help(
                        "give one property a value per width class, or confirm it with \
                         `defineOptions({ fixedLayout: true })`",
                    ),
            );
        }
    }
}

/// Whether a subtree says anything a screen reader could read out.
fn holds_text(children: &[Node]) -> bool {
    children.iter().any(|child| {
        let mut found = false;
        child.visit(&mut |node| {
            if matches!(node, Node::Text { .. }) {
                found = true;
            }
        });
        found
    })
}

/// Every event a component emits, reported when it was never declared.
pub fn check_events(component: &Component) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    component.body.visit(&mut |node| {
        let Node::Element { element } = node else {
            return;
        };
        for handler in &element.handlers {
            let Action::Emit { event, args } = &handler.action else {
                continue;
            };
            let Some(declared) = component.event(event) else {
                let mut diagnostic = Diagnostic::error(Code::EmitUndeclared)
                    .message(format!("nothing declares an event called `{event}`"))
                    .at(&component.source, handler.span, "emitted here");
                diagnostic =
                    match diag::closest(event, component.events.iter().map(|e| e.name.as_str())) {
                        Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
                        None => diagnostic.help(format!(
                            "declare it with `defineEmits<{{ {event}: [] }}>()`"
                        )),
                    };
                diagnostics.push(diagnostic);
                continue;
            };
            if declared.params.len() != args.len() {
                diagnostics.push(
                    Diagnostic::error(Code::EmitUndeclared)
                        .message(format!(
                            "`{event}` carries {} value{}, and was given {}",
                            declared.params.len(),
                            if declared.params.len() == 1 { "" } else { "s" },
                            args.len()
                        ))
                        .at(&component.source, handler.span, "emitted here"),
                );
            }
        }
    });
    diagnostics
}

/// Every piece of state a handler writes to, reported when it was never declared.
pub fn check_state_writes(component: &Component) -> Vec<Diagnostic> {
    let names: Vec<&str> = component.state.iter().map(|s| s.name.as_str()).collect();
    let mut diagnostics = Vec::new();
    component.body.visit(&mut |node| {
        let Node::Element { element } = node else {
            return;
        };
        for handler in &element.handlers {
            let name = match &handler.action {
                Action::SetState { name, .. } | Action::ToggleState { name } => name,
                Action::Emit { .. } => continue,
            };
            if !names.contains(&name.as_str()) {
                diagnostics.push(
                    Diagnostic::error(Code::PropUndeclared)
                        .message(format!("`{name}` is not a piece of local state"))
                        .at(&component.source, handler.span, "written here")
                        .help(format!("declare it with `const {name} = ref(...)`")),
                );
            }
        }
    });
    diagnostics
}

/// Write every default an adapter declares into the calls that leave it out.
///
/// A platform default is the one thing that can make three targets disagree without anybody
/// writing a difference: a glyph the same in the source came out ten points on one client and
/// twenty-two pixels on another, because each adapter had started somewhere of its own. Saying
/// the number once in the declaration and writing it into all three calls is what closes that.
fn say_adapter_defaults(node: &mut Node, adapters: &Adapters) {
    if let Node::Element { element } = node {
        if let Some(adapter) = adapters.get(element.kind.name()) {
            for (name, value) in adapter.defaults() {
                if element.attribute(name).is_none() {
                    element.attributes.push(ir::Attribute::uniform(
                        name,
                        ir::Value::Expr {
                            expr: ir::Expr::Number {
                                value,
                                span: element.span,
                            },
                        },
                        element.span,
                    ));
                }
            }
        }
        for child in &mut element.children {
            say_adapter_defaults(child, adapters);
        }
    }
}

/// Work out what each derived value holds, which the emitters write as its type.
///
/// A derived value is one expression, so its type is the expression's. Where that cannot be told
/// it is left unset and each emitter falls back, which is better than a confident wrong answer.
fn give_computed_types(component: &mut Component) {
    let mut known: Vec<(String, ir::Type)> = Vec::new();
    for prop in &component.props {
        known.push((prop.name.clone(), prop.ty.clone()));
    }
    for state in &component.state {
        known.push((state.name.clone(), state.ty.clone()));
    }
    // A derived value may read an earlier one, so they are typed in the order they were written.
    for index in 0..component.computed.len() {
        let found = type_of(&component.computed[index].expr, &known);
        if let Some(ty) = found.clone() {
            known.push((component.computed[index].name.clone(), ty));
        }
        if component.computed[index].ty.is_none() {
            component.computed[index].ty = found;
        }
    }
}

/// The type an expression holds, where Weft can tell.
fn type_of(expr: &Expr, known: &[(String, ir::Type)]) -> Option<ir::Type> {
    use ir::Type;
    Some(match expr {
        Expr::Text { .. } | Expr::Translation { .. } => Type::Text,
        Expr::Int { .. } => Type::Int,
        // The room a device takes at an edge is a length, which is a number of points, and a turn
        // of a loop is a share of the way round, from nothing to one.
        Expr::Number { .. } | Expr::Inset { .. } | Expr::Turn { .. } => Type::Number,
        // Whether somebody asked for less movement is a yes or a no.
        Expr::Bool { .. } | Expr::StillPreferred { .. } => Type::Bool,
        Expr::Token { token, .. } => Type::Token { kind: token.kind },
        // Nothing says nothing about what it stands in for, and a property of a model is the
        // app's business rather than Weft's.
        // A keyword is a name from a fixed set, and which set depends on the attribute it is
        // given to, so like nothing it has no type of its own to check anything against.
        Expr::Nothing { .. } | Expr::Keyword { .. } => return None,
        // A list written out holds a list of whatever is in it; an empty one says only that it
        // is a list, which is all a caller needs to leave it out.
        Expr::List { items, .. } => Type::List {
            of: Box::new(items.first().and_then(|item| type_of(item, known))?),
        },
        // A run of numbers is a list of them, which is what a loop over one walks.
        Expr::Range { .. } => Type::List {
            of: Box::new(Type::Int),
        },
        Expr::Ref { name, path, .. } => {
            if !path.is_empty() {
                return None;
            }
            known
                .iter()
                .find(|(declared, _)| declared == name)
                .map(|(_, ty)| ty.clone())?
        }
        Expr::Index { list, .. } => match type_of(list, known)? {
            Type::List { of } => *of,
            _ => return None,
        },
        Expr::Call { builtin, .. } => match builtin {
            ir::Builtin::Count => Type::Int,
            ir::Builtin::IsEmpty | ir::Builtin::Contains => Type::Bool,
            ir::Builtin::Trim
            | ir::Builtin::Uppercase
            | ir::Builtin::Lowercase
            | ir::Builtin::Text => Type::Text,
            ir::Builtin::Round | ir::Builtin::Min | ir::Builtin::Max | ir::Builtin::Clamp => {
                Type::Number
            }
            // A style at a size is still a style, which no component reads as a value.
            ir::Builtin::At => return None,
        },
        Expr::Unary { op, operand, .. } => match op {
            ir::UnaryOp::Not => Type::Bool,
            ir::UnaryOp::Negate => type_of(operand, known)?,
        },
        Expr::Binary {
            op, left, right, ..
        } => {
            if op.is_comparison() || op.is_logical() {
                Type::Bool
            } else if *op == BinaryOp::Coalesce {
                match type_of(left, known)? {
                    Type::Optional { of } => *of,
                    other => other,
                }
            } else {
                // Adding text to anything joins text; otherwise a whole number only stays whole
                // when both sides are whole.
                let left = type_of(left, known);
                let right = type_of(right, known);
                match (left, right) {
                    (Some(Type::Text), _) | (_, Some(Type::Text)) => Type::Text,
                    (Some(Type::Int), Some(Type::Int)) => Type::Int,
                    (Some(_), Some(_)) => Type::Number,
                    _ => return None,
                }
            }
        }
        // Both arms of a choice hold the same thing, or Weft cannot say what it holds.
        Expr::Conditional {
            then, otherwise, ..
        } => {
            let then = type_of(then, known)?;
            if then == type_of(otherwise, known)? {
                then
            } else {
                return None;
            }
        }
    })
}

/// The cases each enum-typed prop or piece of state can hold.
/// What every prop and piece of state holds, by name.
fn declared_types(component: &Component) -> Vec<(String, ir::Type)> {
    component
        .props
        .iter()
        .map(|prop| (prop.name.clone(), prop.ty.clone()))
        .chain(
            component
                .state
                .iter()
                .map(|state| (state.name.clone(), state.ty.clone())),
        )
        .collect()
}

fn enum_names(component: &Component) -> Vec<(String, Vec<String>)> {
    let mut found = Vec::new();
    let types = component
        .props
        .iter()
        .map(|prop| (&prop.name, &prop.ty))
        .chain(component.state.iter().map(|state| (&state.name, &state.ty)));
    for (name, ty) in types {
        if let ir::Type::Enum { cases } = innermost(ty) {
            found.push((name.clone(), cases.clone()));
        }
    }
    found
}

/// The type inside a list or an optional, which is where an enum hides.
fn innermost(ty: &ir::Type) -> &ir::Type {
    match ty {
        ir::Type::List { of } | ir::Type::Optional { of } => innermost(of),
        other => other,
    }
}

/// Every circle of components that use each other, as the path around each one.
///
/// A component that uses itself, directly or through others, draws forever. The circle is a fact
/// about the project rather than about one component, so it is found once over all of them.
pub fn cycles(components: &[Component]) -> Vec<Diagnostic> {
    let names: Vec<&str> = components.iter().map(|one| one.name.as_str()).collect();
    let mut out = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for component in components {
        let mut path = vec![component.name.clone()];
        if let Some(circle) = walk(component, components, &names, &mut path) {
            // One circle is one problem, however many of its components are visited first.
            let mut sorted = circle.clone();
            sorted.sort();
            let key = sorted.join(" ");
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            out.push(
                Diagnostic::error(Code::ComponentCycle)
                    .message(format!(
                        "`{}` uses itself, through {}",
                        circle[0],
                        circle.join(" → ")
                    ))
                    .at(&component.source, component.body.span(), "drawn here")
                    .help(
                        "pass what differs in as a prop, or move the shared part into a third \
                         component",
                    ),
            );
        }
    }
    out
}

/// Walk what `component` uses, depth first, and report the first circle back to the start.
fn walk(
    component: &Component,
    components: &[Component],
    names: &[&str],
    path: &mut Vec<String>,
) -> Option<Vec<String>> {
    for used in uses(component, names) {
        if used == path[0] {
            return Some(path.clone());
        }
        if path.contains(&used) {
            continue;
        }
        let Some(next) = components.iter().find(|one| one.name == used) else {
            continue;
        };
        path.push(used);
        if let Some(found) = walk(next, components, names, path) {
            return Some(found);
        }
        path.pop();
    }
    None
}

/// Every component this one uses, by name, without repeats.
fn uses(component: &Component, names: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && let ElementKind::Component { name } = &element.kind
            && names.contains(&name.as_str())
            && !found.contains(name)
        {
            found.push(name.clone());
        }
    });
    found
}

/// Which kind of number a value is: one a platform counts with, or one it measures with.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A whole number, which every platform spells as an integer.
    Whole,
    /// A fractional one, which every platform spells as a double.
    Fractional,
}

/// Every name a property holds, where the property holds a fixed set of them.
///
/// A property that is not here takes a value rather than a name, or takes a name whose set is the
/// app's own — a prop of its own fixed cases, which `check_enum_comparisons` holds instead.
fn keywords_for(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "fit" => &["fill", "fit"],
        "axis" => &["horizontal", "vertical"],
        "anchor" => &["top", "bottom", "leading", "trailing"],
        "weight" => &[
            "thin",
            "ultraLight",
            "light",
            "regular",
            "medium",
            "semibold",
            "bold",
            "heavy",
            "black",
        ],
        "align" => &[
            "leading",
            "trailing",
            "center",
            "top",
            "bottom",
            "topLeading",
            "topTrailing",
            "bottomLeading",
            "bottomTrailing",
        ],
        _ => return None,
    })
}
