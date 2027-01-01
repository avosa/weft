//! Reading a `SwiftUI` view body into the Weft view tree.
//!
//! A view is a call with an optional trailing block, wrapped in zero or more modifier layers.
//! The reader unwraps the modifiers first, so the element and what is on it arrive together.

use diag::{Code, Diagnostic};
use ir::{
    Action, Attribute, Branch, Element, ElementKind, Expr, Node as IrNode, Primitive, Responsive,
    TextPart, Value, Width, WidthClass,
};
use read_tree::{Node, Scope};

use crate::expr;

/// What reading a view needs beyond the tree.
pub struct View<'a> {
    /// The file, for diagnostics.
    pub path: &'a std::path::Path,
    /// The names the body may read.
    pub scope: &'a Scope,
}

impl View<'_> {
    /// Read every statement in a block as one node.
    pub fn block(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        let statements = node
            .child_of("statements")
            .map(|statements| statements.children())
            .unwrap_or_default();
        let mut nodes = Vec::new();
        let mut pending: Vec<(Expr, IrNode)> = Vec::new();

        for statement in statements {
            match statement.kind() {
                "if_statement" => {
                    // An `else if` is nested inside its parent, so a sibling `if` is a new
                    // conditional of its own. Merging the two would draw only the first when both
                    // conditions hold, which is not what two ifs mean.
                    Self::flush(&mut pending, &mut nodes);
                    self.conditional(statement, &mut pending, &mut nodes)?;
                    continue;
                }
                "for_statement" => {
                    Self::flush(&mut pending, &mut nodes);
                    nodes.push(self.each(statement)?);
                    continue;
                }
                "switch_statement" => {
                    Self::flush(&mut pending, &mut nodes);
                    nodes.push(self.adaptive(statement)?);
                    continue;
                }
                _ => {}
            }
            Self::flush(&mut pending, &mut nodes);
            nodes.push(self.view(statement)?);
        }
        Self::flush(&mut pending, &mut nodes);

        match nodes.len() {
            0 => Err(Diagnostic::error(Code::MissingTemplate)
                .message("this view draws nothing")
                .at(self.path, node.span(), "here")
                .help("a component's body holds at least one view")),
            1 => Ok(nodes.remove(0)),
            _ => {
                let span = nodes
                    .iter()
                    .map(IrNode::span)
                    .reduce(diag::Span::join)
                    .unwrap_or_default();
                Ok(IrNode::Fragment {
                    children: nodes,
                    span,
                })
            }
        }
    }

    /// Turn a finished chain of branches into one conditional node.
    fn flush(pending: &mut Vec<(Expr, IrNode)>, nodes: &mut Vec<IrNode>) {
        if pending.is_empty() {
            return;
        }
        let branches: Vec<Branch> = pending
            .drain(..)
            .map(|(condition, body)| Branch { condition, body })
            .collect();
        let span = branches
            .iter()
            .map(|branch| branch.body.span())
            .reduce(diag::Span::join)
            .unwrap_or_default();
        nodes.push(IrNode::Conditional {
            branches,
            fallback: None,
            span,
        });
    }

    /// An `if`, with however many `else if` branches follow it and an optional `else`.
    fn conditional(
        &self,
        node: Node<'_>,
        pending: &mut Vec<(Expr, IrNode)>,
        nodes: &mut Vec<IrNode>,
    ) -> Result<(), Diagnostic> {
        let children = node.children();
        let condition = children
            .first()
            .copied()
            .ok_or_else(|| self.needs(node, "a condition"))?;
        let body = children
            .iter()
            .find(|child| child.kind() == "statements")
            .copied()
            .ok_or_else(|| self.needs(node, "something to draw"))?;

        pending.push((
            expr::read(condition, self.scope, self.path)?,
            self.statements(body)?,
        ));

        // The grammar nests `else if` as another if_statement, and `else` as a second block.
        if let Some(nested) = children.iter().find(|child| child.kind() == "if_statement") {
            return self.conditional(*nested, pending, nodes);
        }
        let blocks: Vec<Node<'_>> = children
            .into_iter()
            .filter(|child| child.kind() == "statements")
            .collect();
        if let Some(fallback) = blocks.get(1) {
            let branches: Vec<Branch> = pending
                .drain(..)
                .map(|(condition, body)| Branch { condition, body })
                .collect();
            let span = node.span();
            nodes.push(IrNode::Conditional {
                branches,
                fallback: Some(Box::new(self.statements(*fallback)?)),
                span,
            });
        }
        Ok(())
    }

    /// A `ForEach`, written as Swift's own `for` inside a view builder.
    fn each(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        let children = node.children();
        // The item rides in a pattern; the list is the expression beside it.
        let item = node
            .child_of("pattern")
            .map(|pattern| pattern.text().trim().to_owned())
            .ok_or_else(|| self.needs(node, "a name for each item"))?;
        // A loop walks a list, or counts: `for at in 0 ..< places` draws one view per position.
        let counted = children
            .iter()
            .find(|child| child.kind() == "range_expression")
            .copied();
        let list = counted
            .or_else(|| {
                children
                    .iter()
                    .find(|child| {
                        matches!(child.kind(), "navigation_expression" | "simple_identifier")
                    })
                    .copied()
            })
            .ok_or_else(|| self.needs(node, "a list to walk"))?;
        let body = children
            .iter()
            .find(|child| child.kind() == "statements")
            .copied()
            .ok_or_else(|| self.needs(node, "something to draw for each item"))?;

        let mut scope = self.scope.clone();
        scope.bind(&item, ir::Binding::LoopItem);
        let inner = View {
            path: self.path,
            scope: &scope,
        };

        let mut drawn = inner.statements(body)?;
        // What the item is called by, said on the element the loop draws, belongs to the loop.
        let key = Self::key_of(&mut drawn)
            .unwrap_or_else(|| Expr::bound(item.clone(), ir::Binding::LoopItem, node.span()));
        Ok(IrNode::Each {
            item,
            index: None,
            list: expr::read(list, self.scope, self.path)?,
            key,
            body: Box::new(drawn),
            span: node.span(),
        })
    }

    /// The key an item is drawn under, taken off the element that carried it.
    fn key_of(node: &mut IrNode) -> Option<Expr> {
        let IrNode::Element { element } = node else {
            return None;
        };
        let at = element.attributes.iter().position(|a| a.name == "key")?;
        let attribute = element.attributes.remove(at);
        match attribute.value.base() {
            Some(ir::Value::Expr { expr }) => Some(expr.clone()),
            _ => None,
        }
    }

    /// `switch weftWidth { case .compact: … }`, which draws a different tree at each width.
    ///
    /// The arms inherit upward, so the `default:` an emitter writes holds the largest arm again
    /// and says nothing new. Reading it back would double that arm, so it is read only when it is
    /// the whole switch.
    fn adaptive(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        let subject = node
            .children()
            .into_iter()
            .find(|child| matches!(child.kind(), "simple_identifier" | "navigation_expression"))
            .map(|child| child.text().trim().to_owned())
            .unwrap_or_default();
        let by_window = match subject.as_str() {
            "weftWidth" => false,
            "weftWindowWidth" => true,
            other => {
                return Err(Diagnostic::error(Code::UnsupportedStatement)
                    .message(format!("`switch {other}` is not something Weft reads"))
                    .at(self.path, node.span(), "here")
                    .help(
                        "a switch in a Weft component is over `weftWidth`, or `weftWindowWidth` \
                         to read the window rather than the space the parent gives",
                    ));
            }
        };

        let mut arms: Responsive<IrNode> = Responsive::default();
        let mut fallback: Option<IrNode> = None;
        for entry in node.children_of("switch_entry") {
            let Some(body) = entry.child_of("statements") else {
                continue;
            };
            let Some(pattern) = entry.child_of("switch_pattern") else {
                fallback = Some(self.statements(body)?);
                continue;
            };
            let written = pattern.text().trim().trim_start_matches('.').to_owned();
            let class = written.parse::<WidthClass>().map_err(|error| {
                Diagnostic::error(Code::UnknownWidthClass)
                    .message(error.to_string())
                    .at(self.path, pattern.span(), "here")
                    .help("the classes are compact, medium, expanded, large and xlarge")
            })?;
            arms.insert(class, self.statements(body)?);
        }

        if arms.is_empty() {
            let Some(fallback) = fallback else {
                return Err(self.needs(node, "something to draw at some width"));
            };
            arms.insert(WidthClass::Compact, fallback);
        }
        Ok(IrNode::Adaptive {
            arms,
            by_window,
            span: node.span(),
        })
    }

    /// Every statement in a block, as one node.
    fn statements(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        let mut nodes = Vec::new();
        let mut pending: Vec<(Expr, IrNode)> = Vec::new();
        for statement in node.children() {
            match statement.kind() {
                // A comment is a comment, wherever a person puts one.
                "comment" | "multiline_comment" => continue,
                "if_statement" => {
                    // An `else if` is nested inside its parent, so a sibling `if` is a new
                    // conditional of its own. Merging the two would draw only the first when both
                    // conditions hold, which is not what two ifs mean.
                    Self::flush(&mut pending, &mut nodes);
                    self.conditional(statement, &mut pending, &mut nodes)?;
                    continue;
                }
                "for_statement" => {
                    Self::flush(&mut pending, &mut nodes);
                    nodes.push(self.each(statement)?);
                    continue;
                }
                "switch_statement" => {
                    Self::flush(&mut pending, &mut nodes);
                    nodes.push(self.adaptive(statement)?);
                    continue;
                }
                _ => {}
            }
            Self::flush(&mut pending, &mut nodes);
            nodes.push(self.view(statement)?);
        }
        Self::flush(&mut pending, &mut nodes);
        match nodes.len() {
            0 => Err(self.needs(node, "something to draw")),
            1 => Ok(nodes.remove(0)),
            _ => Ok(IrNode::Fragment {
                children: nodes,
                span: node.span(),
            }),
        }
    }

    /// One view: its element, its children and the modifiers on it.
    pub fn view(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        let (base, modifiers) = unwrap(node);
        let mut element = self.element(base)?;
        for modifier in &modifiers {
            self.apply(&mut element, modifier)?;
        }
        Ok(IrNode::element(element))
    }

    /// The element a call names, with its arguments and its block read.
    fn element(&self, node: Node<'_>) -> Result<Element, Diagnostic> {
        let name = node
            .children()
            .into_iter()
            .next()
            .filter(|child| child.kind() == "simple_identifier")
            .map(|child| child.text().to_owned())
            .ok_or_else(|| self.needs(node, "a view's name"))?;

        let kind = match Primitive::from_name(&name) {
            Some(primitive) => ElementKind::Primitive { primitive },
            None => match name.as_str() {
                // The three Weft writes for a primitive, read back as that primitive.
                "Column" | "Group" => ElementKind::Primitive {
                    primitive: Primitive::VStack,
                },
                "WeftImage" => ElementKind::Primitive {
                    primitive: Primitive::Image,
                },
                "ScrollView" => ElementKind::Primitive {
                    primitive: Primitive::Scroll,
                },
                "LazyVGrid" => ElementKind::Primitive {
                    primitive: Primitive::Grid,
                },
                "ProgressView" => ElementKind::Primitive {
                    primitive: Primitive::Progress,
                },
                "WeftFlow" => ElementKind::Primitive {
                    primitive: Primitive::Flow,
                },
                _ => ElementKind::Component { name: name.clone() },
            },
        };
        let mut element = Element::new(kind, node.span());

        let suffix = node.child_of("call_suffix");
        let arguments: Vec<Node<'_>> = suffix
            .and_then(|suffix| suffix.child_of("value_arguments"))
            .map(|values| values.children_of("value_argument"))
            .unwrap_or_default();

        for argument in &arguments {
            self.argument(&mut element, *argument, &name)?;
        }

        if let Some(block) = suffix.and_then(|suffix| suffix.child_of("lambda_literal"))
            && let Some(statements) = block.child_of("statements")
        {
            let inner = self.statements(statements)?;
            element.children = match inner {
                IrNode::Fragment { children, .. } => children,
                other => vec![other],
            };
        }

        Ok(element)
    }

    /// One argument, as the attribute, handler or text it stands for.
    fn argument(
        &self,
        element: &mut Element,
        node: Node<'_>,
        name: &str,
    ) -> Result<(), Diagnostic> {
        let label = node
            .child_of("value_argument_label")
            .map(|label| label.text().to_owned());
        let value = node
            .children()
            .into_iter()
            .find(|child| child.kind() != "value_argument_label")
            .ok_or_else(|| self.needs(node, "a value"))?;

        match label.as_deref() {
            // `Button(action:label:)` names its label, which holds the children. Any other
            // component is free to have a prop called label, and it is a value like any other.
            Some("label") if name == "Button" => {
                let block = value
                    .child_of("lambda_literal")
                    .or_else(|| value.find("lambda_literal"))
                    .and_then(|lambda| lambda.child_of("statements"))
                    .ok_or_else(|| self.needs(value, "something to draw inside it"))?;
                let inner = self.statements(block)?;
                element.children.extend(match inner {
                    IrNode::Fragment { children, .. } => children,
                    other => vec![other],
                });
            }
            // `Button(action:)` is the one argument that is a handler.
            Some("action") if name == "Button" => {
                element.handlers.push(ir::Handler {
                    event: "tap".to_owned(),
                    action: self.action(value)?,
                    span: node.span(),
                });
            }
            // A grid's columns are written as a list of items repeated, and the one number in
            // that list is the column count.
            Some("columns") => self.columns(element, node, value)?,
            Some("spacing" | "alignment" | "url" | "name" | "fit") => {
                let attribute = match label.as_deref() {
                    Some("alignment") => "align",
                    Some(other) => other,
                    None => unreachable!("the label was matched above"),
                };
                element.attributes.push(Attribute {
                    name: attribute.to_owned(),
                    value: self.responsive(value)?,
                    span: node.span(),
                });
            }
            // An unlabelled argument to a `ScrollView` is which way it scrolls.
            None if name == "ScrollView" => {
                element.attributes.push(Attribute {
                    name: "axis".to_owned(),
                    value: self.responsive(value)?,
                    span: node.span(),
                });
            }
            // An unlabelled argument to a `Slot` either names it or says which item the caller is
            // drawing: a name tells two different slots apart, and a number lets one slot be
            // filled once per picture in a mosaic.
            None if name == "Slot" => {
                let value = self.responsive(value)?;
                let named = matches!(
                    value.base().and_then(ir::Value::expr),
                    Some(ir::Expr::Text { .. })
                );
                element.attributes.push(Attribute {
                    name: if named { "name" } else { "index" }.to_owned(),
                    value,
                    span: node.span(),
                });
            }
            // An unlabelled first argument to `Text` is its content.
            None if name == "Text" => {
                element.children.push(IrNode::Text {
                    parts: text_parts(value, self.scope, self.path)?,
                    span: node.span(),
                });
            }
            None => {
                element.attributes.push(Attribute {
                    name: "value".to_owned(),
                    value: self.responsive(value)?,
                    span: node.span(),
                });
            }
            // A component declares its events as callbacks, so `onGreet:` is a handler.
            Some(other) if is_event(other) => {
                element.handlers.push(ir::Handler {
                    event: crate::event_of(other),
                    action: self.action(value)?,
                    span: node.span(),
                });
            }
            Some(other) => {
                element.attributes.push(Attribute {
                    name: other.to_owned(),
                    value: self.responsive(value)?,
                    span: node.span(),
                });
            }
        }
        Ok(())
    }

    /// `.weftMotion(duration, value:, curve:)`: how long a change takes, what changing starts it,
    /// and the curve it follows where the design names one.
    fn motion(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        for (at, name) in ["motion", "motion-value", "curve"].into_iter().enumerate() {
            let Some(argument) = modifier.arguments.get(at) else {
                continue;
            };
            element.attributes.push(Attribute {
                name: name.to_owned(),
                value: self.responsive(*argument)?,
                span: modifier.span,
            });
        }
        Ok(())
    }

    /// One modifier, as whatever it sets on the element.
    /// The traits Weft carries: a heading, which a reader lists and jumps between, and the
    /// chosen one of its kind, said as a condition on `.isSelected`.
    fn traits(
        &self,
        element: &mut Element,
        modifier: &Modifier<'_>,
        first: Option<Node<'_>>,
    ) -> Result<(), Diagnostic> {
        let said = first.map(|node| node.text()).unwrap_or_default();
        if !said.contains("isSelected") {
            element.a11y.heading = true;
            return Ok(());
        }
        let node = first.ok_or_else(|| self.needs(modifier.node, "a condition"))?;
        element.a11y.selected = Some(if said.contains('?') {
            self.value(condition_node(node).unwrap_or(node))?
        } else {
            Value::Expr {
                expr: Expr::Bool {
                    value: true,
                    span: modifier.span,
                },
            }
        });
        Ok(())
    }

    fn apply(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        let first = modifier.arguments.first().copied();
        let value = |view: &Self| -> Result<Responsive<Value>, Diagnostic> {
            first
                .ok_or_else(|| view.needs(modifier.node, "a value"))
                .and_then(|node| view.responsive(node))
        };
        // What a screen reader is told is one value: a label that changed with the width would be
        // a different label, not a different layout.
        let single = |view: &Self| -> Result<Value, Diagnostic> {
            first
                .ok_or_else(|| view.needs(modifier.node, "a value"))
                .and_then(|node| view.value(node))
        };

        match modifier.name {
            // `.padding(16)` is every side; `.padding(.top, 16)` is one, and `.horizontal` or
            // `.vertical` are a pair. Each is its own attribute, so nothing is dropped on the way
            // through.
            "padding" => self.padding(element, modifier, first)?,
            "background" => {
                element.attributes.push(Attribute {
                    name: "background".to_owned(),
                    value: value(self)?,
                    span: modifier.span,
                });
            }
            "foregroundStyle" | "foregroundColor" => {
                element.attributes.push(Attribute {
                    name: "foreground".to_owned(),
                    value: value(self)?,
                    span: modifier.span,
                });
            }
            "weftType" | "font" => {
                element.attributes.push(Attribute {
                    name: "type".to_owned(),
                    value: value(self)?,
                    span: modifier.span,
                });
            }
            // One word heavier than the line it sits in: an artist's name against a title, a
            // total against its parts. The type token sets the rest.
            "fontWeight" => {
                element.attributes.push(Attribute {
                    name: "weight".to_owned(),
                    value: value(self)?,
                    span: modifier.span,
                });
            }
            // `.id(x)` names what the item is, which is the key of the loop around it rather
            // than anything about the element itself.
            "id" => element.attributes.push(Attribute {
                name: "key".to_owned(),
                value: value(self)?,
                span: modifier.span,
            }),
            // What moves when something changes: how long it takes, and the value whose change
            // starts it. Arrangement over time is still arrangement, so every platform writes
            // its own form of exactly this.
            "weftMotion" => self.motion(element, modifier)?,
            // A modifier whose whole meaning is one attribute of the same shape: what a line may
            // do (how many there are, how far apart they sit, how far apart their letters do),
            // where a scroll opens, how solid the thing is, and how far round it is turned.
            said @ ("lineLimit"
            | "lineSpacing"
            | "tracking"
            | "defaultScrollAnchor"
            | "disabled"
            | "opacity") => {
                element.attributes.push(Attribute {
                    name: plain_name(said).to_owned(),
                    value: value(self)?,
                    span: modifier.span,
                });
            }
            // Digits that line up, said as one word with nothing to it.
            "monospacedDigit" => Self::lined_digits(element, modifier),
            // The shape a picture is made for, so nothing invents a crop of its own. The fill or
            // fit beside it is how the platform spells the same choice Weft makes with `fit`.
            "aspectRatio" => {
                element.attributes.push(Attribute {
                    name: "aspect".to_owned(),
                    value: value(self)?,
                    span: modifier.span,
                });
            }
            "clipShape" => self.radius(element, modifier)?,
            "overlay" => self.overlay(element, modifier)?,
            "weftBorder" => self.border(element, modifier)?,
            "weftTurn" => self.turn(element, modifier)?,
            "scaleEffect" => self.scaled(element, modifier)?,
            "weftNudge" => self.nudge(element, modifier)?,
            "weftShadow" => self.shadow(element, modifier)?,
            "frame" => self.frame(element, modifier)?,
            "accessibilityLabel" => element.a11y.label = Some(single(self)?),
            "accessibilityHint" => element.a11y.hint = Some(single(self)?),
            // What the element reads as right now, which a reader announces every time it moves.
            "accessibilityValue" => element.a11y.value = Some(single(self)?),
            // A share of the container, which is how `SwiftUI` spells a fraction of a parent. The
            // fraction is whatever the closure multiplies the length by, which is usually a prop.
            "containerRelativeFrame" => self.share(element, modifier)?,
            "onTapGesture" => self.double_tap(element, modifier)?,
            "multilineTextAlignment" => Self::text_alignment(element, modifier),
            "accessibilityHidden" => element.a11y.hidden = true,
            // Where this falls in the order a reader walks the screen.
            "accessibilitySortPriority" => element.a11y.order = Some(single(self)?),
            "accessibilityElement" => element.a11y.merge_children = true,
            // The traits Weft carries: a heading, which a reader lists and jumps between, and
            // the chosen one of its kind, said as a condition on `.isSelected`.
            "accessibilityAddTraits" => self.traits(element, modifier, first)?,
            other => {
                return Err(Diagnostic::error(Code::UnknownDirective)
                    .message(format!("`.{other}` is not a modifier Weft reads"))
                    .at(self.path, modifier.span, "here")
                    .help(
                        "the modifiers are padding, background, foregroundStyle, weftType, \
                         fontWeight, lineLimit, opacity, clipShape, weftBorder, weftTurn, \
                         weftNudge, weftShadow, frame, \
                         multilineTextAlignment, aspectRatio and the accessibility ones",
                    ));
            }
        }
        Ok(())
    }

    /// A share of the container: the axis names which side it is a share of, and whatever the
    /// closure multiplies the length by is the share.
    /// `.overlay(alignment: .leading) { … }` — what is drawn over a view, at the size that view
    /// ended up. A stack would decide the size between them; an overlay follows what it covers.
    ///
    /// A rule is the exception: this platform colours one by drawing a colour over it, which is
    /// the foreground every target draws it in rather than a view of its own.
    fn overlay(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        if element.kind.primitive() == Some(Primitive::Divider)
            && let Some(argument) = modifier.arguments.first()
            && modifier
                .node
                .child_of("call_suffix")
                .and_then(|suffix| suffix.child_of("lambda_literal"))
                .is_none()
        {
            element.attributes.push(Attribute {
                name: "foreground".to_owned(),
                value: self.responsive(*argument)?,
                span: modifier.span,
            });
            return Ok(());
        }
        let alignment = modifier
            .arguments
            .iter()
            .map(|node| node.text().trim().to_owned())
            .find_map(|written| {
                written
                    .strip_prefix("alignment:")
                    .map(|named| named.trim().trim_start_matches('.').to_owned())
            });
        // The closure on this modifier's own call, not one further in.
        let Some(lambda) = modifier
            .node
            .child_of("call_suffix")
            .and_then(|suffix| suffix.child_of("lambda_literal"))
        else {
            return Err(self.needs(modifier.node, "something to draw over it"));
        };
        // `block` is given what holds the statements, not the statements themselves.
        element.overlay = Some(Box::new(ir::Overlay {
            alignment,
            body: self.block(lambda)?,
        }));
        Ok(())
    }

    fn share(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        let axis = modifier
            .arguments
            .first()
            .map(|node| node.text().trim().trim_start_matches('.').to_owned())
            .unwrap_or_default();
        // The closure on this modifier's own call, not one further in: a stack's trailing closure
        // is a `lambda_literal` too, and it is the one `find` would reach first.
        let Some(lambda) = modifier
            .node
            .child_of("call_suffix")
            .and_then(|suffix| suffix.child_of("lambda_literal"))
        else {
            return Err(self.needs(modifier.node, "a share of the length"));
        };
        let Some(multiplied) = lambda.find("multiplicative_expression") else {
            return Err(self.needs(lambda, "the length multiplied by a share"));
        };
        let Some(share) = multiplied.children().into_iter().next_back() else {
            return Err(self.needs(multiplied, "a share"));
        };
        element.attributes.push(Attribute {
            name: if axis == "vertical" {
                "height-share".to_owned()
            } else {
                "width-share".to_owned()
            },
            value: self.responsive(share)?,
            span: modifier.span,
        });
        Ok(())
    }

    /// How the lines of a paragraph sit against each other, which is the same word a stack uses
    /// for its children.
    fn text_alignment(element: &mut Element, modifier: &Modifier<'_>) {
        let keyword = modifier
            .arguments
            .first()
            .map(|node| node.text().trim().trim_start_matches('.').to_owned())
            .unwrap_or_default();
        element.attributes.push(Attribute::uniform(
            "align",
            Value::Keyword { keyword },
            modifier.span,
        ));
    }

    /// A hairline, written the way the other Weft modifiers are: the colour, then its width.
    fn border(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        let first = modifier.arguments.first().copied();
        let colour = first
            .ok_or_else(|| self.needs(modifier.node, "a colour"))
            .and_then(|node| self.responsive(node))?;
        element.attributes.push(Attribute {
            name: "border".to_owned(),
            value: colour,
            span: modifier.span,
        });
        if let Some(width) = modifier.arguments.get(1) {
            element.attributes.push(Attribute {
                name: "border-width".to_owned(),
                value: self.responsive(*width)?,
                span: modifier.span,
            });
        }
        // An edge drawn in dashes says the shape of something that is not there yet, and how long
        // each dash is rides the edge the way its width does.
        if let Some(dash) = modifier.arguments.get(2) {
            element.attributes.push(Attribute {
                name: "border-dash".to_owned(),
                value: self.responsive(*dash)?,
                span: modifier.span,
            });
        }
        Ok(())
    }

    /// How far round something is turned, in degrees clockwise.
    ///
    /// A decorative card fanned behind another is arrangement, not animation: it is turned once
    /// and stays there, and every platform turns a view the same way.
    fn turn(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        let degrees = modifier
            .arguments
            .first()
            .copied()
            .ok_or_else(|| self.needs(modifier.node, "an angle in degrees"))
            .and_then(|node| self.responsive(node))?;
        element.attributes.push(Attribute {
            name: "rotation".to_owned(),
            value: degrees,
            span: modifier.span,
        });
        Ok(())
    }

    /// How much bigger or smaller something is drawn than the room it was given, which is what a
    /// badge breathing on a bar is made of.
    fn scaled(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        let factor = modifier
            .arguments
            .first()
            .copied()
            .ok_or_else(|| self.needs(modifier.node, "how much bigger or smaller"))
            .and_then(|node| self.responsive(node))?;
        element.attributes.push(Attribute {
            name: "scale".to_owned(),
            value: factor,
            span: modifier.span,
        });
        Ok(())
    }

    /// How far something sits from where the layout put it, which is how a fan is drawn.
    fn nudge(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        for argument in &modifier.arguments {
            let label = argument
                .child_of("value_argument_label")
                .map(|label| label.text().to_owned())
                .unwrap_or_default();
            let name = match label.as_str() {
                "x" => "nudge-x",
                "y" => "nudge-y",
                _ => return Err(self.needs(*argument, "`x:` or `y:`")),
            };
            element.attributes.push(Attribute {
                name: name.to_owned(),
                value: self.responsive(*argument)?,
                span: modifier.span,
            });
        }
        Ok(())
    }

    /// A second tap on a button: `.onTapGesture(count: 2, perform: { … })`. The single tap stays
    /// the button's own, and waits out the beat a second tap would land in.
    fn double_tap(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        let mut perform = None;
        for argument in &modifier.arguments {
            let label = argument
                .child_of("value_argument_label")
                .map(|label| label.text().to_owned())
                .unwrap_or_default();
            let value = argument
                .children()
                .into_iter()
                .find(|child| child.kind() != "value_argument_label")
                .ok_or_else(|| self.needs(*argument, "a value"))?;
            match label.as_str() {
                "count" if value.text().trim() == "2" => {}
                "perform" => perform = Some(self.action(value)?),
                _ => return Err(self.needs(*argument, "`count: 2` and `perform:`")),
            }
        }
        let Some(action) = perform else {
            return Err(self.needs(modifier.node, "`perform:` with what a second tap does"));
        };
        element.handlers.push(ir::Handler {
            event: "double-tap".to_owned(),
            action,
            span: modifier.span,
        });
        Ok(())
    }

    /// The depth under something: a colour, how far it spreads, and how far down it falls.
    fn shadow(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        for argument in &modifier.arguments {
            let label = argument
                .child_of("value_argument_label")
                .map(|label| label.text().to_owned())
                .unwrap_or_default();
            let name = match label.as_str() {
                "color" => "shadow",
                "radius" => "shadow-radius",
                // How far the shadow is cast. Every shadow in a design falls downward: left
                // unsaid it sat evenly around the thing, so a tile meant to be lifted off the
                // page read flat against it.
                "y" => "shadow-cast",
                _ => return Err(self.needs(*argument, "`color:`, `radius:` or `y:`")),
            };
            element.attributes.push(Attribute {
                name: name.to_owned(),
                value: self.responsive(*argument)?,
                span: modifier.span,
            });
        }
        Ok(())
    }

    /// A frame, which is how a width reaches the IR.
    fn frame(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        for argument in &modifier.arguments {
            let label = argument
                .child_of("value_argument_label")
                .map(|label| label.text().to_owned())
                .unwrap_or_default();
            let text = argument.text();
            // The two axes are read the same way; which one a value lands on is the label.
            // A cap said as "no cap" is a fill. A condition choosing between no cap and the
            // content's own width is a width every platform writes, so it is read as one. A
            // condition choosing between no cap and a figure is two kinds of width in one
            // expression, and reading it as a plain fill dropped the figure without a word.
            let no_cap = fills(text);
            let fill_or_fit = fills_or_fits(text);
            if text.contains("infinity") && !no_cap && fill_or_fit.is_none() {
                return Err(Diagnostic::error(Code::CappedAndFilled)
                    .at(self.path, modifier.span, "here")
                    .help(
                        "say the two shapes as two branches: the thing that fills in one, the \
                         thing that is capped in the other",
                    ));
            }
            if let Some(turned) = fill_or_fit
                && let Some(axis) = match label.as_str() {
                    "maxWidth" => Some("width"),
                    "maxHeight" => Some("height"),
                    _ => None,
                }
                && let Some(asked) = condition_node(*argument)
            {
                let read = expr::read(asked, self.scope, self.path)?;
                let when = if turned {
                    // Said the other way round — `nil` first — which is the same width with the
                    // condition turned over.
                    Expr::Unary {
                        op: ir::UnaryOp::Not,
                        operand: Box::new(read),
                        span: modifier.span,
                    }
                } else {
                    read
                };
                element.attributes.push(Attribute::uniform(
                    axis,
                    Value::Width {
                        width: Width::FillWhen {
                            when: Box::new(when),
                        },
                    },
                    modifier.span,
                ));
                continue;
            }
            // Where what is inside sits once the frame is bigger than it. Dropped on the way
            // through, a row told to fill and hold its leading edge filled and centred instead,
            // and a column of them came out ragged, each line starting somewhere new.
            if label == "alignment" {
                let named = text
                    .split(':')
                    .next_back()
                    .unwrap_or_default()
                    .trim()
                    .trim_start_matches('.')
                    .to_owned();
                if !named.is_empty() {
                    element.attributes.push(Attribute::uniform(
                        "frame-align",
                        Value::Keyword { keyword: named },
                        modifier.span,
                    ));
                }
                continue;
            }
            let (axis, size) = match label.as_str() {
                "maxWidth" if no_cap => ("width", Width::Fill),
                "maxWidth" => ("width", self.capped(*argument)?),
                "width" => ("width", self.sized(*argument)?),
                "maxHeight" if no_cap => ("height", Width::Fill),
                "maxHeight" => ("height", self.capped(*argument)?),
                "height" => ("height", self.sized(*argument)?),
                // A minimum is the platform's touch target, which every emitter writes itself.
                _ => continue,
            };
            element.attributes.push(Attribute::uniform(
                axis,
                Value::Width { width: size },
                modifier.span,
            ));
        }
        Ok(())
    }

    /// How many columns a grid has, which rides inside the platform's own list of items.
    fn columns(
        &self,
        element: &mut Element,
        node: Node<'_>,
        value: Node<'_>,
    ) -> Result<(), Diagnostic> {
        // The count rides inside the platform's own list of items, so what is read is
        // that one argument, which may itself differ by width.
        if let Some(count) = value.find_all("value_argument").into_iter().find(|node| {
            node.child_of("value_argument_label")
                .is_some_and(|label| label.text().trim() == "count")
        }) {
            element.attributes.push(Attribute {
                name: "columns".to_owned(),
                value: self.responsive(count)?,
                span: node.span(),
            });
            return Ok(());
        }
        let text = value.text();
        // Written either as the platform's own list of items, whose `count:` is the one
        // number that matters, or as that count on its own.
        let count = text
            .rsplit_once("count:")
            .and_then(|(_, rest)| rest.trim().trim_end_matches(')').trim().parse::<i64>().ok())
            .or_else(|| text.trim().parse::<i64>().ok())
            .ok_or_else(|| self.needs(value, "a column count, such as `count: 4`"))?;
        element.attributes.push(Attribute::uniform(
            "columns",
            ir::Value::Expr {
                expr: ir::Expr::Int {
                    value: count,
                    span: node.span(),
                },
            },
            node.span(),
        ));
        Ok(())
    }

    /// The corner radius inside a `.clipShape(.rect(cornerRadius: x))`, which is how Weft writes
    /// a rounded shape.
    fn radius(&self, element: &mut Element, modifier: &Modifier<'_>) -> Result<(), Diagnostic> {
        if let Some(radius) = modifier
            .arguments
            .iter()
            .find_map(|node| node.inner("value_argument"))
        {
            // Rounded at one end only names which end, and names both of that end's corners with
            // the same value; the first of them says the whole of it.
            let said = modifier.arguments.first().map_or("", Node::text);
            let name = if said.contains("topLeadingRadius") {
                "radius-top"
            } else if said.contains("bottomLeadingRadius") {
                "radius-bottom"
            } else {
                "radius"
            };
            element.attributes.push(Attribute {
                name: name.to_owned(),
                value: self.responsive(radius)?,
                span: modifier.span,
            });
        }
        Ok(())
    }

    /// A padding, as every side or as the ones it names. `.padding(16)` is all of them;
    /// `.padding(.top, 16)` is one, and `.horizontal` or `.vertical` are a pair.
    fn padding(
        &self,
        element: &mut Element,
        modifier: &Modifier<'_>,
        first: Option<Node<'_>>,
    ) -> Result<(), Diagnostic> {
        let edge = first.and_then(|node| {
            let text = node.text().trim().to_owned();
            text.strip_prefix('.').map(str::to_owned)
        });
        let (name, amount) = match (edge, modifier.arguments.len()) {
            (Some(edge), 2) => (
                format!("padding-{}", padding_edge(&edge)),
                modifier.arguments.get(1).copied(),
            ),
            // `.padding(.top)` with no amount is the platform's own default, which Weft
            // has no number for.
            (Some(edge), _) => {
                return Err(Diagnostic::error(Code::UnknownDirective)
                    .message(format!("`.padding(.{edge})` says no amount"))
                    .at(self.path, modifier.span, "here")
                    .help("write the amount, such as `.padding(.top, 16)`"));
            }
            (None, _) => ("padding".to_owned(), first),
        };
        let value = amount
            .ok_or_else(|| self.needs(modifier.node, "a value"))
            .and_then(|node| self.responsive(node))?;
        element.attributes.push(Attribute {
            name,
            value,
            span: modifier.span,
        });
        Ok(())
    }

    /// How wide or how tall a `frame` says, which is a number where one is written and otherwise
    /// a value worked out as the component draws.
    ///
    /// A literal stays a literal: a fixed size is checked against a phone-only design and a size
    /// worked out while drawing cannot be.
    fn sized(&self, argument: Node<'_>) -> Result<Width, Diagnostic> {
        if let Some(value) = number(argument) {
            return Ok(Width::Fixed { value });
        }
        let held = argument
            .children()
            .into_iter()
            .next_back()
            .unwrap_or(argument);
        Ok(Width::Given {
            value: Box::new(expr::read(held, self.scope, self.path)?),
        })
    }

    /// A limit: a literal where one was written, and otherwise a limit worked out while drawing.
    ///
    /// A literal stays a literal for the same reason a fixed size does — it is what a phone-only
    /// design is checked against — but a panel that may take two thirds of the screen and no more
    /// knows that number only once the screen is there.
    fn capped(&self, argument: Node<'_>) -> Result<Width, Diagnostic> {
        if let Some(limit) = number(argument) {
            return Ok(Width::Max { limit });
        }
        let held = argument
            .children()
            .into_iter()
            .next_back()
            .unwrap_or(argument);
        Ok(Width::GivenMax {
            value: Box::new(expr::read(held, self.scope, self.path)?),
        })
    }

    /// The action a handler argument stands for.
    fn action(&self, node: Node<'_>) -> Result<Action, Diagnostic> {
        let text = node.text().trim().to_owned();
        // A closure that toggles state, which is what Weft writes for a toggle.
        if let Some(name) = text
            .strip_suffix(".toggle() }")
            .and_then(|head| head.trim_start_matches('{').split_whitespace().next_back())
        {
            return Ok(Action::ToggleState {
                name: name.to_owned(),
            });
        }
        if let Some(block) = node
            .child_of("statements")
            .or_else(|| node.find("statements"))
        {
            let statements = block.children();
            if let Some(first) = statements.first() {
                if first.kind() == "assignment" {
                    let children = first.children();
                    let name = children
                        .first()
                        .map(|node| node.text().to_owned())
                        .unwrap_or_default();
                    let value = children
                        .last()
                        .copied()
                        .ok_or_else(|| self.needs(node, "a value to assign"))?;
                    return Ok(Action::SetState {
                        name,
                        value: expr::read(value, self.scope, self.path)?,
                    });
                }
                if first.kind() == "call_expression" {
                    return self.emit(*first);
                }
            }
        }
        // A bare closure name is the event itself, which is how Weft writes an emit.
        if node.kind() == "simple_identifier" {
            return Ok(Action::Emit {
                event: event_of(node.text()),
                args: Vec::new(),
            });
        }
        Err(self.needs(node, "a handler that reports an event or changes state"))
    }

    /// A call inside a handler, which is an emit.
    fn emit(&self, node: Node<'_>) -> Result<Action, Diagnostic> {
        let name = node
            .children()
            .into_iter()
            .next()
            .map(|child| child.text().to_owned())
            .unwrap_or_default();
        let arguments: Vec<Node<'_>> = node
            .child_of("call_suffix")
            .and_then(|suffix| suffix.child_of("value_arguments"))
            .map(|values| values.children_of("value_argument"))
            .unwrap_or_default();
        let mut args = Vec::new();
        for argument in arguments {
            args.push(expr::read(argument, self.scope, self.path)?);
        }
        Ok(Action::Emit {
            event: event_of(&name),
            args,
        })
    }

    /// One value, read as a token where it is one.
    /// One attribute's value, which may be a different value at each width class.
    ///
    /// `weftWidth.pick(compact: a, expanded: b)` is the spelling every emitter writes and every
    /// reader reads, so a responsive value survives a round trip through any of the three.
    fn responsive(&self, node: Node<'_>) -> Result<Responsive<Value>, Diagnostic> {
        let inner = Self::unlabelled(node).unwrap_or(node);
        let Some(arguments) = pick_arguments(inner) else {
            return Ok(Responsive::uniform(self.value(node)?));
        };
        let mut out: Responsive<Value> = Responsive::default();
        for argument in arguments {
            let label = argument
                .child_of("value_argument_label")
                .map(|label| label.text().trim().to_owned())
                .ok_or_else(|| self.needs(argument, "a width class, such as `compact:`"))?;
            let class = label.parse::<WidthClass>().map_err(|error| {
                Diagnostic::error(Code::UnknownWidthClass)
                    .message(error.to_string())
                    .at(self.path, argument.span(), "here")
                    .help("the classes are compact, medium, expanded, large and xlarge")
            })?;
            out.insert(class, self.value(argument)?);
        }
        if out.is_empty() {
            return Ok(Responsive::uniform(self.value(node)?));
        }
        Ok(out)
    }

    /// The value inside a labelled argument, where the node is one.
    fn unlabelled(node: Node<'_>) -> Option<Node<'_>> {
        if node.kind() != "value_argument" {
            return None;
        }
        node.children()
            .into_iter()
            .find(|child| child.kind() != "value_argument_label")
    }

    fn value(&self, node: Node<'_>) -> Result<Value, Diagnostic> {
        let inner = if node.kind() == "value_argument" {
            node.children()
                .into_iter()
                .find(|child| child.kind() != "value_argument_label")
                .ok_or_else(|| self.needs(node, "a value"))?
        } else {
            node
        };
        // `.small` is a name from a fixed set, which every platform spells its own way.
        let text = inner.text().trim();
        if let Some(keyword) = text.strip_prefix('.')
            && !keyword.contains('(')
        {
            return Ok(Value::Keyword {
                keyword: keyword.to_owned(),
            });
        }
        let expr = expr::read(inner, self.scope, self.path)?;
        Ok(match expr {
            Expr::Token { token, .. } => Value::Token { token },
            other => Value::Expr { expr: other },
        })
    }

    fn needs(&self, node: Node<'_>, what: &str) -> Diagnostic {
        read_tree::outside_subset(self.path, node.span(), node.text().trim(), what)
    }
}

/// One modifier in a chain.
struct Modifier<'a> {
    name: &'a str,
    arguments: Vec<Node<'a>>,
    node: Node<'a>,
    span: diag::Span,
}

/// Whether an argument's label names an event: `onGreet` does, `onboarding` does not.
fn is_event(label: &str) -> bool {
    label
        .strip_prefix("on")
        .is_some_and(|rest| rest.chars().next().is_some_and(char::is_uppercase))
}

/// The arguments of a `weftWidth.pick(…)` call, when the node is one.
fn pick_arguments(node: Node<'_>) -> Option<Vec<Node<'_>>> {
    if node.kind() != "call_expression" {
        return None;
    }
    let target = node.children().into_iter().next()?;
    if target.kind() != "navigation_expression" {
        return None;
    }
    let written = target.text().trim();
    if written != "weftWidth.pick" && written != "weftWindowWidth.pick" {
        return None;
    }
    let arguments = node
        .child_of("call_suffix")
        .and_then(|suffix| suffix.child_of("value_arguments"))
        .map(|values| values.children_of("value_argument"))
        .unwrap_or_default();
    Some(arguments)
}

/// Peel a modifier chain apart, innermost first.
fn unwrap(node: Node<'_>) -> (Node<'_>, Vec<Modifier<'_>>) {
    let mut modifiers = Vec::new();
    let mut current = node;
    while let Some(inner) = current.children().into_iter().next() {
        if current.kind() == "call_expression" && inner.kind() == "navigation_expression" {
            let Some(suffix) = inner.child_of("navigation_suffix") else {
                break;
            };
            let name = suffix
                .find("simple_identifier")
                .map(|identifier| identifier.text())
                .unwrap_or_default();
            let arguments = current
                .child_of("call_suffix")
                .and_then(|suffix| suffix.child_of("value_arguments"))
                .map(|values| values.children_of("value_argument"))
                .unwrap_or_default();
            modifiers.push(Modifier {
                name,
                arguments,
                node: current,
                span: current.span(),
            });
            let Some(next) = inner.children().into_iter().next() else {
                break;
            };
            current = next;
            continue;
        }
        break;
    }
    modifiers.reverse();
    (current, modifiers)
}

/// The event a closure name stands for: `onLike` is `like`.
fn event_of(name: &str) -> String {
    let stripped = name.strip_prefix("on").unwrap_or(name);
    let mut chars = stripped.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => name.to_owned(),
    }
}

/// A number written in a frame argument.
fn number(node: Node<'_>) -> Option<f64> {
    // The value itself, not a literal found somewhere inside it. Searching the whole subtree read
    // `at % 5 == 0 ? 16 : 9` as the number 5 — a height nobody wrote, taken from the middle of a
    // condition, with the two real answers dropped and nothing said about it.
    let said = node.text();
    let said = said.trim();
    let said = said
        .split_once(':')
        .map_or(said, |(label, value)| {
            if label
                .trim()
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_')
            {
                value
            } else {
                said
            }
        })
        .trim();
    said.parse().ok()
}

/// One piece of text, which may be an interpolation.
fn text_parts(
    node: Node<'_>,
    scope: &Scope,
    path: &std::path::Path,
) -> Result<Vec<TextPart>, Diagnostic> {
    if node.kind() != "line_string_literal" {
        return Ok(vec![TextPart::Interpolation {
            expr: expr::read(node, scope, path)?,
        }]);
    }
    // A string holds its literal runs and its interpolations in the order they were written, and
    // text that mixes them is the ordinary case: "Hello \(name), welcome".
    let mut parts = Vec::new();
    for child in node.children() {
        match child.kind() {
            "line_str_text" => parts.push(TextPart::Literal {
                text: child.text().to_owned(),
            }),
            "interpolated_expression" => {
                let Some(inner) = child.children().first().copied() else {
                    continue;
                };
                parts.push(TextPart::Interpolation {
                    expr: expr::read(inner, scope, path)?,
                });
            }
            _ => {}
        }
    }
    if parts.is_empty() {
        parts.push(TextPart::Literal {
            text: expr::string_text(node),
        });
    }
    Ok(parts)
}

/// The side a `SwiftUI` edge names, in the words Weft uses for them.
fn padding_edge(edge: &str) -> &str {
    match edge {
        "horizontal" => "x",
        "vertical" => "y",
        "leading" => "leading",
        "trailing" => "trailing",
        "bottom" => "bottom",
        other => other,
    }
}

impl View<'_> {
    /// Digits held to one width. A count or a clock drawn in a proportional face shifts every time
    /// a digit changes, so a timer counting down wobbles and a tally jumps as it passes ten. Every
    /// platform can hold a digit to one width and each spells it its own way, which is exactly
    /// what one word here is for.
    fn lined_digits(element: &mut Element, modifier: &Modifier<'_>) {
        element.attributes.push(Attribute::uniform(
            "digits",
            Value::Keyword {
                keyword: "lined".to_owned(),
            },
            modifier.span,
        ));
    }
}

/// The Weft name a plainly-named `SwiftUI` modifier carries: one attribute, same shape, no work.
fn plain_name(said: &str) -> &'static str {
    match said {
        "lineLimit" => "line-limit",
        "lineSpacing" => "line-spacing",
        "tracking" => "tracking",
        "defaultScrollAnchor" => "anchor",
        "disabled" => "disabled",
        _ => "opacity",
    }
}

/// Whether a width is a condition between filling and taking the width of what is inside it —
/// `cond ? .infinity : nil` — and whether it is said the other way round. Nothing where the width is
/// not that shape at all.
fn fills_or_fits(text: &str) -> Option<bool> {
    let said = text.trim();
    let said = said.split_once(':').map_or(said, |(_, value)| value).trim();
    let (_, answers) = said.split_once('?')?;
    let (yes, no) = answers.split_once(':')?;
    if fills(yes.trim()) && no.trim() == "nil" {
        return Some(false);
    }
    if yes.trim() == "nil" && fills(no.trim()) {
        return Some(true);
    }
    None
}

/// The condition a ternary asks, as the node that says it.
fn condition_node(argument: Node<'_>) -> Option<Node<'_>> {
    let held = argument
        .find("ternary_expression")
        .or_else(|| argument.child_of("ternary_expression"))
        .unwrap_or(argument);
    held.children().into_iter().next()
}

/// Whether a width argument says "no cap" and nothing else. `.infinity` alone is a fill; the word
/// inside a condition, an operation or a call is part of something larger, and a width that is
/// partly a fill is not a width any platform can write.
fn fills(text: &str) -> bool {
    let said = text.trim();
    let said = said.split_once(':').map_or(said, |(_, value)| value).trim();
    said == ".infinity" || said == "CGFloat.infinity" || said == "Double.infinity"
}
