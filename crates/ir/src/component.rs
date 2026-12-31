//! A whole component: its signature, its local state and its view tree.

use diag::Span;
use serde::{Deserialize, Serialize};

use crate::expr::Expr;
use crate::node::Node;
pub use crate::target::Language;
use crate::ty::Type;

/// A model type a component's props refer to, and where it is imported from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Import {
    /// The type's name.
    pub name: String,
    /// The module, as written in the source.
    pub module: String,
}

/// One declared prop.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Prop {
    /// Its name.
    pub name: String,
    /// Its type.
    pub ty: Type,
    /// The value used when the prop is not given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Expr>,
    /// What the prop is for, carried into the generated code as documentation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// Where it was declared.
    #[serde(default, skip_serializing_if = "crate::component::span_is_zero")]
    pub span: Span,
}

impl Prop {
    /// Whether the prop may be left out.
    pub fn is_optional(&self) -> bool {
        self.ty.is_optional() || self.default.is_some()
    }
}

/// One declared event.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Its name.
    pub name: String,
    /// Its payload, in order, each with the name the author gave it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Param>,
    /// Where it was declared.
    #[serde(default, skip_serializing_if = "crate::component::span_is_zero")]
    pub span: Span,
}

/// One value an event carries.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Param {
    /// Its name.
    pub name: String,
    /// Its type.
    pub ty: Type,
}

/// One piece of local state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// Its name.
    pub name: String,
    /// Its type.
    pub ty: Type,
    /// Its starting value.
    pub initial: Expr,
    /// Where it was declared.
    #[serde(default, skip_serializing_if = "crate::component::span_is_zero")]
    pub span: Span,
}

/// One value derived from props and state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Computed {
    /// Its name.
    pub name: String,
    /// Its type, once the check pass has worked it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ty: Option<Type>,
    /// How it is worked out.
    pub expr: Expr,
    /// Where it was declared.
    #[serde(default, skip_serializing_if = "crate::component::span_is_zero")]
    pub span: Span,
}

pub(crate) fn span_is_zero(span: &Span) -> bool {
    *span == Span::ZERO
}

/// A component, as every reader produces it and every emitter writes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Component {
    /// Its name, which matches its file name.
    pub name: String,
    /// The language its one source file is written in.
    pub language: Language,
    /// The source file, relative to the project root.
    pub source: std::path::PathBuf,
    /// What the component is for, carried into the generated code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// Model types the props refer to.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<Import>,
    /// Its props.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Prop>,
    /// Its events.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Event>,
    /// Its local state.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub state: Vec<State>,
    /// Its derived values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub computed: Vec<Computed>,
    /// Its view tree.
    pub body: Node,
    /// Whether the author has confirmed the component draws the same at every width.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fixed_layout: bool,
}

impl Component {
    /// The prop with this name.
    pub fn prop(&self, name: &str) -> Option<&Prop> {
        self.props.iter().find(|p| p.name == name)
    }

    /// The event with this name.
    pub fn event(&self, name: &str) -> Option<&Event> {
        self.events.iter().find(|e| e.name == name)
    }

    /// The piece of state with this name.
    pub fn state(&self, name: &str) -> Option<&State> {
        self.state.iter().find(|s| s.name == name)
    }

    /// The derived value with this name.
    pub fn computed(&self, name: &str) -> Option<&Computed> {
        self.computed.iter().find(|c| c.name == name)
    }

    /// Every name a template may read, in one list, because they share one namespace.
    pub fn declared_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::with_capacity(
            self.props.len() + self.state.len() + self.computed.len() + self.events.len(),
        );
        names.extend(self.props.iter().map(|p| p.name.as_str()));
        names.extend(self.state.iter().map(|s| s.name.as_str()));
        names.extend(self.computed.iter().map(|c| c.name.as_str()));
        names.extend(self.events.iter().map(|e| e.name.as_str()));
        names
    }

    /// Every model type the generated code has to import, without repeats.
    pub fn models(&self) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for ty in self
            .props
            .iter()
            .map(|p| &p.ty)
            .chain(self.state.iter().map(|s| &s.ty))
            .chain(
                self.events
                    .iter()
                    .flat_map(|e| e.params.iter().map(|p| &p.ty)),
            )
        {
            for model in ty.models() {
                if !found.contains(&model) {
                    found.push(model);
                }
            }
        }
        found
    }

    /// Whether the component adapts to width anywhere.
    pub fn is_responsive(&self) -> bool {
        self.body.is_responsive()
    }

    /// Whether anything in the component reads a phrase from the app's catalogue.
    pub fn translates(&self) -> bool {
        let mut found = false;
        self.body.visit(&mut |node| {
            if let Node::Text { parts, .. } = node {
                for part in parts {
                    if let crate::TextPart::Interpolation { expr } = part {
                        expr.visit(&mut |inner| {
                            if matches!(inner, Expr::Translation { .. }) {
                                found = true;
                            }
                        });
                    }
                }
            }
            if let Node::Element { element } = node {
                for attribute in &element.attributes {
                    for (_, value) in attribute.value.entries() {
                        if let Some(expr) = value.expr() {
                            expr.visit(&mut |inner| {
                                if matches!(inner, Expr::Translation { .. }) {
                                    found = true;
                                }
                            });
                        }
                    }
                }
                for value in [&element.a11y.label, &element.a11y.hint]
                    .into_iter()
                    .flatten()
                {
                    if let Some(expr) = value.expr() {
                        expr.visit(&mut |inner| {
                            if matches!(inner, Expr::Translation { .. }) {
                                found = true;
                            }
                        });
                    }
                }
            }
        });
        found
            || self.computed.iter().any(|one| {
                let mut holds = false;
                one.expr.visit(&mut |inner| {
                    if matches!(inner, Expr::Translation { .. }) {
                        holds = true;
                    }
                });
                holds
            })
    }

    /// Whether the component draws children a caller passes without naming them, which every
    /// platform spells as one more parameter and the call site spells as a block.
    ///
    /// A slot with a name of its own is its own parameter, counted by `slot_names`. A component
    /// can have both — a pile names its mark and fills a slot per face — so the two are asked
    /// separately rather than one standing for the other.
    pub fn takes_content(&self) -> bool {
        let mut found = false;
        self.body.visit(&mut |node| {
            if let crate::Node::Element { element } = node
                && element.kind.primitive() == Some(crate::Primitive::Slot)
                && element.slot_name().is_none()
            {
                found = true;
            }
        });
        found
    }

    /// The slots this component draws by name, in the order they first appear.
    ///
    /// A component with named slots takes one block per name rather than one block: a row that
    /// draws a mark beside a name and a button at its end wants each filled separately, and a
    /// caller that had to tell them apart by number would read as a puzzle.
    pub fn slot_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        self.body.visit(&mut |node| {
            if let crate::Node::Element { element } = node
                && element.kind.primitive() == Some(crate::Primitive::Slot)
                && let Some(name) = element.slot_name()
                && !names.iter().any(|known| known == name)
            {
                names.push(name.to_owned());
            }
        });
        names
    }

    /// Whether the children a caller passes are drawn once per item rather than once: a mosaic
    /// of pictures fills the same slot for each tile, and each platform spells that as a block
    /// taking the item's place in the row.
    pub fn content_takes_index(&self) -> bool {
        let mut found = false;
        self.body.visit(&mut |node| {
            if let crate::Node::Element { element } = node
                && element.kind.primitive() == Some(crate::Primitive::Slot)
                && element.attribute("index").is_some()
            {
                found = true;
            }
        });
        found
    }

    /// Every prop and piece of state that already holds text, by name. A value that is text does
    /// A default read against its prop's type: a whole number given to a `Number` is that number,
    /// so `var above: Double = 8` and `above: Double = 8.0` are one default on every platform.
    pub fn widened(default: Option<Expr>, ty: &Type) -> Option<Expr> {
        match (default, ty) {
            (Some(Expr::Int { value, span }), Type::Number) => Some(Expr::Number {
                #[allow(clippy::cast_precision_loss)]
                value: value as f64,
                span,
            }),
            (other, _) => other,
        }
    }

    /// Every prop that holds a bare number, which a platform reads as points when it stands
    /// where a length goes: the height a dock reaches, which a toast sits above.
    pub fn number_names(&self) -> Vec<String> {
        self.props
            .iter()
            .filter(|prop| matches!(prop.ty, Type::Int | Type::Number))
            .map(|prop| prop.name.clone())
            .collect()
    }

    /// Every name in scope that already holds a length.
    ///
    /// A size worked out while drawing has its units put on it, and a value that is already a
    /// design length has them: asking for a length in units it already carries is what a target
    /// refuses.
    pub fn length_names(&self) -> Vec<String> {
        let dimension = |ty: &Type| {
            matches!(
                ty,
                Type::Token {
                    kind: crate::TokenKind::Dimension
                }
            )
        };
        self.props
            .iter()
            .filter(|prop| dimension(&prop.ty))
            .map(|prop| prop.name.clone())
            .chain(
                self.state
                    .iter()
                    .filter(|one| dimension(&one.ty))
                    .map(|one| one.name.clone()),
            )
            .chain(
                self.computed
                    .iter()
                    .filter(|one| one.ty.as_ref().is_some_and(dimension))
                    .map(|one| one.name.clone()),
            )
            .collect()
    }

    /// not need a template around it to be drawn as text.
    pub fn text_names(&self) -> Vec<String> {
        self.props
            .iter()
            .filter(|prop| prop.ty.holds_text())
            .map(|prop| prop.name.clone())
            .chain(
                self.computed
                    .iter()
                    .filter(|one| one.ty.as_ref().is_some_and(crate::Type::holds_text))
                    .map(|one| one.name.clone()),
            )
            .collect()
    }

    /// Every prop and piece of state that may be absent, by name.
    pub fn optional_names(&self) -> Vec<String> {
        self.props
            .iter()
            .filter(|prop| prop.ty.is_optional())
            .map(|prop| prop.name.clone())
            .chain(
                self.computed
                    .iter()
                    .filter(|one| one.ty.as_ref().is_some_and(crate::Type::is_optional))
                    .map(|one| one.name.clone()),
            )
            .collect()
    }

    /// Whether anything in the component reads the width the parent gave.
    pub fn reads_parent_width(&self) -> bool {
        self.body.reads_parent_width()
    }

    /// Whether anything in the component switches on the window's width.
    pub fn reads_window_width(&self) -> bool {
        self.body.reads_window_width()
    }

    /// Whether anything in the component reads whether less movement was asked for.
    ///
    /// Weft carries motion, so it carries that setting; a target that has to wire a reader in
    /// asks this before writing one.
    pub fn reads_still_preferred(&self) -> bool {
        let mut reads = false;
        let mut look = |expr: &Expr| {
            expr.visit(&mut |held| {
                if matches!(held, Expr::StillPreferred { .. }) {
                    reads = true;
                }
            });
        };
        self.body.visit_exprs(&mut look);
        for computed in &self.computed {
            look(&computed.expr);
        }
        reads
    }

    /// Whether the component should be asked to confirm a phone-only design.
    ///
    /// A collection that draws identically from a phone to a desktop monitor is usually an
    /// oversight, so Weft asks rather than guessing.
    pub fn needs_adaptive_confirmation(&self) -> bool {
        !self.fixed_layout && !self.is_responsive() && self.body.holds_collection()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::{Element, Primitive};

    fn component() -> Component {
        Component {
            name: "PostCard".into(),
            language: Language::known(Language::VUE),
            source: "weft/components/PostCard.ui.vue".into(),
            doc: None,
            imports: vec![Import {
                name: "Post".into(),
                module: "@app/models".into(),
            }],
            props: vec![Prop {
                name: "post".into(),
                ty: Type::Model {
                    name: "Post".into(),
                    module: "@app/models".into(),
                },
                default: None,
                doc: None,
                span: Span::ZERO,
            }],
            events: vec![Event {
                name: "like".into(),
                params: Vec::new(),
                span: Span::ZERO,
            }],
            state: vec![State {
                name: "expanded".into(),
                ty: Type::Bool,
                initial: Expr::Bool {
                    value: false,
                    span: Span::ZERO,
                },
                span: Span::ZERO,
            }],
            computed: Vec::new(),
            body: Node::element(Element::primitive(Primitive::VStack, Span::ZERO)),
            fixed_layout: false,
        }
    }

    #[test]
    fn every_declared_name_shares_one_namespace() {
        let c = component();
        assert_eq!(c.declared_names(), vec!["post", "expanded", "like"]);
        assert!(c.prop("post").is_some());
        assert!(c.state("expanded").is_some());
        assert!(c.event("like").is_some());
        assert!(c.computed("label").is_none());
    }

    #[test]
    fn lists_each_model_once() {
        let mut c = component();
        c.events[0].params.push(Param {
            name: "post".into(),
            ty: Type::Model {
                name: "Post".into(),
                module: "@app/models".into(),
            },
        });
        assert_eq!(c.models(), vec!["Post"]);
    }

    #[test]
    fn a_phone_only_collection_is_asked_about() {
        let mut c = component();
        c.body = Node::element(Element::primitive(Primitive::List, Span::ZERO));
        assert!(c.needs_adaptive_confirmation());
        c.fixed_layout = true;
        assert!(!c.needs_adaptive_confirmation());
    }

    #[test]
    fn a_component_without_a_collection_is_not_asked() {
        assert!(!component().needs_adaptive_confirmation());
    }

    #[test]
    fn an_optional_prop_is_one_with_a_default_or_an_optional_type() {
        let mut prop = Prop {
            name: "count".into(),
            ty: Type::Int,
            default: None,
            doc: None,
            span: Span::ZERO,
        };
        assert!(!prop.is_optional());
        prop.default = Some(Expr::Int {
            value: 0,
            span: Span::ZERO,
        });
        assert!(prop.is_optional());
    }

    #[test]
    fn round_trips_through_json() {
        let c = component();
        let text = serde_json::to_string(&c).unwrap();
        let back: Component = serde_json::from_str(&text).unwrap();
        assert_eq!(c, back);
    }
}
