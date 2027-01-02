//! Reading a component's contract off the component.
//!
//! Nothing here interprets: every section is what the source says, gathered into the shape a
//! report, a reviewer and a capture can all read. A component that paints with a token names that
//! token here; one that holds a ratio says so; one that answers a tap says how many times.

use std::collections::BTreeSet;

use ir::{
    Attribute, Axis, Component, Contract, ContractState, Holding, Node, Primitive, TokenRef, Value,
    Width, WidthClass,
};

/// What this component promises, read off what it says.
pub fn contract(component: &Component) -> Contract {
    let mut out = Contract {
        component: component.name.clone(),
        ..Contract::default()
    };
    if component.fixed_layout {
        out.geometry.holds.insert(Holding::SameAtEveryWidth);
    }
    component.body.visit(&mut |node| {
        let Node::Element { element } = node else {
            return;
        };
        for attribute in &element.attributes {
            read_attribute(&mut out, attribute);
        }
        read_element(&mut out, element);
        read_unsaid(&mut out, element);
    });
    out.adaptive = widths(component);
    out
}

/// One attribute's share of the contract: which section it belongs to and what it says there.
fn read_attribute(out: &mut Contract, attribute: &Attribute) {
    let named = tokens_of(attribute);
    match attribute.name.as_str() {
        "spacing" => out.spacing.gaps.extend(named),
        name if name.starts_with("padding") => out.spacing.padding.extend(named),
        "foreground" | "color" => out.colour.foreground.extend(named),
        "background" => out.colour.background.extend(named),
        "border" => out.edges.borders.extend(named),
        "radius" | "corner-radius" | "radius-top" | "radius-bottom" => {
            out.edges.radii.extend(named);
        }
        "type" | "text-style" => out.type_styles.extend(named),
        "motion" => out.motion.durations.extend(named),
        "curve" => out.motion.curves.extend(named),
        "disabled" => {
            out.states.insert(ContractState::Disabled);
        }
        "aspect" => {
            out.geometry.holds.insert(Holding::KeepsARatio);
        }
        "width" | "height" => read_measure(out, attribute),
        "width-share" | "height-share" => {
            out.geometry
                .holds
                .insert(if attribute.name == "width-share" {
                    Holding::FillsAcross
                } else {
                    Holding::FillsAlong
                });
        }
        _ => {}
    }
}

/// A width or a height, which says whether the component takes the room it is offered.
fn read_measure(out: &mut Contract, attribute: &Attribute) {
    let across = attribute.name == "width";
    for (_, value) in attribute.value.entries() {
        let Value::Width { width } = value else {
            continue;
        };
        if matches!(width, Width::Fill | Width::FillWhen { .. }) {
            out.geometry.holds.insert(if across {
                Holding::FillsAcross
            } else {
                Holding::FillsAlong
            });
        }
    }
}

/// What a primitive speaks for and said nothing about. A word with no type is drawn in whatever
/// the platform reaches for, which is three faces at three sizes; a control nobody named is a
/// control a reader meets as "button".
fn read_unsaid(out: &mut Contract, element: &ir::Element) {
    let Some(primitive) = element.kind.primitive() else {
        return;
    };
    for axis in primitive.axes() {
        let said = match axis {
            Axis::Type => {
                element.attribute("type").is_some() || element.attribute("text-style").is_some()
            }
            Axis::Colour => {
                element.attribute("foreground").is_some()
                    || element.attribute("color").is_some()
                    || element.attribute("background").is_some()
            }
            Axis::Accessibility => !element.a11y.is_empty() || holds_words(element),
            // Geometry, spacing, edges and interaction are said by what holds the element as
            // often as by the element, so nothing is counted unsaid there: a row's padding is
            // the row's, and a word inside it needs none of its own.
            _ => true,
        };
        if !said {
            *out.unsaid.entry(*axis).or_default() += 1;
        }
    }
}

/// Whether an element carries words anywhere inside it, which is a name for anything that needs
/// one: a control holding a row holding a word is named by that word.
fn holds_words(element: &ir::Element) -> bool {
    element.children.iter().any(|child| {
        let mut found = false;
        child.visit(&mut |node| {
            if matches!(node, Node::Text { .. }) {
                found = true;
            }
        });
        found
    })
}

/// What an element itself says: what it is, what it answers to, and what it tells a reader.
fn read_element(out: &mut Contract, element: &ir::Element) {
    let primitive = element.kind.primitive();
    if primitive == Some(Primitive::Button) {
        out.interaction.controls += 1;
        out.states.insert(ContractState::Pressed);
        out.states.insert(ContractState::Focused);
    }
    if primitive == Some(Primitive::Progress) {
        out.states.insert(ContractState::Loading);
    }
    if element.handler("double-tap").is_some() {
        out.interaction.answers_twice = true;
    }
    if element.handler("tap").is_some() && primitive != Some(Primitive::Button) {
        out.interaction.taps_outside_a_control = true;
    }
    if element.attribute("motion-value").is_some() {
        out.motion.keeps_moving = true;
    }
    let says = &element.a11y;
    let told = &mut out.accessibility;
    told.named += usize::from(says.label.is_some());
    told.valued += usize::from(says.value.is_some());
    told.headings += usize::from(says.heading);
    told.merged += usize::from(says.merge_children);
    told.hidden += usize::from(says.hidden);
    told.ordered += usize::from(says.order.is_some());
    if says.selected.is_some() {
        told.selectable += 1;
        out.states.insert(ContractState::Selected);
    }
}

/// Every token an attribute names, at any width.
fn tokens_of(attribute: &Attribute) -> Vec<TokenRef> {
    let mut found = Vec::new();
    for (_, value) in attribute.value.entries() {
        match value {
            Value::Token { token } => found.push(token.clone()),
            Value::Expr { expr } => found.extend(expr.tokens().into_iter().cloned()),
            _ => {}
        }
    }
    found
}

/// The width classes a component says anything different at: an arrangement written for one, or a
/// value that varies by width.
fn widths(component: &Component) -> BTreeSet<WidthClass> {
    let mut found = BTreeSet::new();
    component.body.visit(&mut |node| match node {
        Node::Adaptive { arms, .. } => {
            found.extend(arms.entries().map(|(class, _)| class));
        }
        Node::Element { element } => {
            for attribute in &element.attributes {
                // One value written for every width says nothing about adapting; two or more
                // is the component saying it draws differently somewhere.
                if attribute.value.entries().count() > 1 {
                    found.extend(attribute.value.entries().map(|(class, _)| class));
                }
            }
        }
        _ => {}
    });
    found
}
