//! Reading a Compose function body into the Weft view tree.
//!
//! A composable is a call with an optional trailing lambda, and its modifier is one argument
//! carrying a chain. The reader reads the chain into attributes, so what the element is and what
//! is on it arrive together.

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
    /// The slots the composable declares, which the body draws by calling them.
    pub slots: &'a [String],
    /// The stack whose block is being read, where a weight is a share of its axis.
    pub within: Option<Primitive>,
}

impl View<'_> {
    /// An arrangement, which says a gap and — where a scroll holds its content at the far end —
    /// that the scroll opens on its newest line. A grid states the same gap on both axes, so the
    /// second one says nothing new.
    fn arrangement(
        &self,
        element: &mut Element,
        value: Node<'_>,
        span: diag::Span,
    ) -> Result<(), Diagnostic> {
        let text = value.text();
        if [
            "Arrangement.Bottom",
            "Arrangement.End",
            "Alignment.Bottom",
            "Alignment.End",
        ]
        .iter()
        .any(|held| text.contains(held))
        {
            element.attributes.push(Attribute {
                name: "anchor".to_owned(),
                value: Responsive::uniform(Value::Keyword {
                    keyword: "bottom".to_owned(),
                }),
                span,
            });
        }
        if let Some(spacing) = value.find("value_argument")
            && element.attribute("spacing").is_none()
        {
            element.attributes.push(Attribute {
                name: "spacing".to_owned(),
                value: self.responsive(spacing)?,
                span,
            });
        }
        Ok(())
    }

    /// Read every statement in a block as one node.
    pub fn block(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        let mut nodes = Vec::new();
        let mut pending: Vec<(Expr, IrNode)> = Vec::new();

        for statement in node.children() {
            match statement.kind() {
                // Declarations were read before the body, so they are skipped here, and a
                // lambda with one statement carries its parameters beside that statement.
                "property_declaration"
                | "lambda_parameters"
                | "comment"
                | "line_comment"
                | "block_comment"
                | "{"
                | "}" => continue,
                "if_expression" => {
                    // An `else if` is nested inside its parent, so a sibling `if` is a new
                    // conditional of its own. Merging the two would draw only the first when both
                    // conditions hold, which is not what two ifs mean.
                    Self::flush(&mut pending, &mut nodes);
                    self.conditional(statement, &mut pending, &mut nodes)?;
                    continue;
                }
                "when_expression" => {
                    Self::flush(&mut pending, &mut nodes);
                    nodes.push(self.adaptive(statement)?);
                    continue;
                }
                // `for (i in 0 until count) { … }` is the same walk `(0 until count).forEach` is,
                // written as a statement. Read as a call it came out as `i()` — the loop variable
                // mistaken for the thing being drawn.
                "for_statement" => {
                    Self::flush(&mut pending, &mut nodes);
                    nodes.push(self.counted(statement)?);
                    continue;
                }
                _ => {}
            }
            // A box holding exactly two views and nothing of its own is what this platform writes
            // for an overlay: the thing, then what is drawn over it. Read back as a stack it would
            // say the size is decided between them, which is the one thing an overlay is not.
            if let Some(covered) = self.overlay(statement)? {
                Self::flush(&mut pending, &mut nodes);
                nodes.push(covered);
                continue;
            }
            if is_each(statement) {
                Self::flush(&mut pending, &mut nodes);
                nodes.push(self.each(statement)?);
                continue;
            }
            // A lazy grid's `item { … }` is the cell's wrapper and nothing of the design: what
            // is written inside it is read in place.
            if is_item(statement) {
                Self::flush(&mut pending, &mut nodes);
                let lambda = statement
                    .find("lambda_literal")
                    .ok_or_else(|| self.needs(statement, "something to draw inside it"))?;
                let inner = lambda.child_of("statements").unwrap_or(lambda);
                match self.block(inner)? {
                    IrNode::Fragment { children, .. } => nodes.extend(children),
                    other => nodes.push(other),
                }
                continue;
            }
            Self::flush(&mut pending, &mut nodes);
            nodes.push(self.view(statement)?);
        }
        Self::flush(&mut pending, &mut nodes);

        match nodes.len() {
            0 => Err(Diagnostic::error(Code::MissingTemplate)
                .message("this composable draws nothing")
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

    /// An `if`, with its `else if` branches and an optional `else`.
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
        let blocks: Vec<Node<'_>> = children
            .iter()
            .filter(|child| matches!(child.kind(), "control_structure_body" | "block"))
            .copied()
            .collect();
        let body = blocks
            .first()
            .copied()
            .ok_or_else(|| self.needs(node, "something to draw"))?;

        pending.push((
            expr::read(condition, self.scope, self.path)?,
            self.inner(body)?,
        ));

        if let Some(nested) = children
            .iter()
            .find(|child| child.kind() == "if_expression")
        {
            return self.conditional(*nested, pending, nodes);
        }
        if let Some(fallback) = blocks.get(1) {
            let branches: Vec<Branch> = pending
                .drain(..)
                .map(|(condition, body)| Branch { condition, body })
                .collect();
            nodes.push(IrNode::Conditional {
                branches,
                fallback: Some(Box::new(self.inner(*fallback)?)),
                span: node.span(),
            });
        }
        Ok(())
    }

    /// `items(list, key = { it.id }) { item -> … }`, or a `forEach` outside a lazy container.
    fn each(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        // `(0 until n).forEach { … }` counts rather than walking a list, and the brackets are
        // the call's, not the range's.
        // `posts.forEach { … }` is called on the list itself, so its own call takes no arguments
        // and anything written inside the lambda is the body's, not the walk's.
        let receiver = node
            .children()
            .first()
            .copied()
            .filter(|target| target.kind() == "navigation_expression")
            .filter(|target| target.text().trim_end().ends_with(".forEach"));
        let arguments: Vec<Node<'_>> = if receiver.is_some() {
            Vec::new()
        } else {
            node.find("value_arguments")
                .map(|values| values.children_of("value_argument"))
                .unwrap_or_default()
        };
        // The trailing lambda draws each item; a `key = { … }` lambda sits among the arguments.
        let lambda = node
            .child_of("annotated_lambda")
            .and_then(|annotated| annotated.child_of("lambda_literal"))
            .or_else(|| node.find_all("lambda_literal").into_iter().next_back())
            .ok_or_else(|| self.needs(node, "something to draw for each item"))?;
        let item = lambda.find("lambda_parameters").map_or_else(
            || "it".to_owned(),
            |parameters| parameters.text().trim().to_owned(),
        );

        // `items(posts, …)` walks the first argument; `posts.forEach { … }` walks the receiver.
        let list = arguments
            .first()
            .copied()
            .or_else(|| receiver.and_then(|nav| nav.children().first().copied()))
            .ok_or_else(|| self.needs(node, "a list to walk"))?;

        let mut scope = self.scope.clone();
        scope.bind(&item, ir::Binding::LoopItem);
        let inner = View {
            path: self.path,
            scope: &scope,
            slots: self.slots,
            within: self.within,
        };
        let body = lambda
            .child_of("block")
            .or_else(|| lambda.child_of("statements"))
            .unwrap_or(lambda);

        // What identifies an item is the `key = { it.id }` lambda, which every lazy container
        // recycles by. Reading the item itself instead made a list recycle on the whole value,
        // so a row kept its neighbour's state when the list changed under it.
        let key = arguments
            .iter()
            .find(|argument| argument.text().trim_start().starts_with("key"))
            .and_then(|argument| argument.find("lambda_literal"))
            .and_then(|found| {
                let inner = found.text().trim().trim_matches(['{', '}']).trim();
                inner.strip_prefix("it.").map(|path| Expr::Ref {
                    binding: ir::Binding::LoopItem,
                    name: item.clone(),
                    path: path.split('.').map(str::to_owned).collect(),
                    span: found.span(),
                })
            })
            .unwrap_or_else(|| Expr::bound(item.clone(), ir::Binding::LoopItem, node.span()));

        Ok(IrNode::Each {
            item: item.clone(),
            index: None,
            list: expr::read(list, self.scope, self.path)?,
            key,
            body: Box::new(inner.block(body)?),
            span: node.span(),
        })
    }

    /// A box whose only business is holding one view and the layer over it.
    fn overlay(&self, node: Node<'_>) -> Result<Option<IrNode>, Diagnostic> {
        let text = node.text();
        let head = text.split('{').next().unwrap_or_default().trim_end();
        if !head.starts_with("Box(") && head != "Box" {
            return Ok(None);
        }
        // A box that places itself is a stack somebody wrote on purpose, not a cover.
        if head.contains("modifier") {
            return Ok(None);
        }
        let IrNode::Element { element } = self.view(node)? else {
            return Ok(None);
        };
        let mut element = element;
        if element.children.len() != 2 {
            return Ok(Some(IrNode::Element { element }));
        }
        let alignment = head
            .split("Alignment.")
            .nth(1)
            .map(|named| named.trim_end_matches(')').trim().to_owned())
            .map(|held| match held.as_str() {
                "CenterStart" => "leading".to_owned(),
                "CenterEnd" => "trailing".to_owned(),
                "TopCenter" => "top".to_owned(),
                "BottomCenter" => "bottom".to_owned(),
                "TopStart" => "topLeading".to_owned(),
                "TopEnd" => "topTrailing".to_owned(),
                "BottomStart" => "bottomLeading".to_owned(),
                "BottomEnd" => "bottomTrailing".to_owned(),
                _ => "center".to_owned(),
            });
        let over = element.children.pop().expect("two children");
        let IrNode::Element { element: mut under } = element.children.pop().expect("two children")
        else {
            return Ok(None);
        };
        under.overlay = Some(Box::new(ir::Overlay {
            alignment,
            body: over,
        }));
        Ok(Some(IrNode::Element { element: under }))
    }

    /// `for (item in list) { … }`, the walk written as a statement rather than as a call.
    fn counted(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        let item = node
            .child_of("variable_declaration")
            .map(|declared| declared.text().trim().to_owned())
            .ok_or_else(|| self.needs(node, "a name for each item"))?;
        // A `for` holds exactly three things: the name, the thing walked, and the body. The `in`
        // and the brackets are not nodes of their own, so the walked thing is whatever is neither
        // the name nor the body.
        let list = node
            .children()
            .into_iter()
            .find(|child| {
                !matches!(
                    child.kind(),
                    "variable_declaration" | "block" | "comment" | "line_comment" | "block_comment"
                )
            })
            .ok_or_else(|| self.needs(node, "a list to walk"))?;
        let mut scope = self.scope.clone();
        scope.bind(&item, ir::Binding::LoopItem);
        let inner = View {
            path: self.path,
            scope: &scope,
            slots: self.slots,
            within: self.within,
        };
        let body = node
            .child_of("block")
            .ok_or_else(|| self.needs(node, "something to draw for each item"))?;
        Ok(IrNode::Each {
            item: item.clone(),
            index: None,
            list: expr::read(list, self.scope, self.path)?,
            key: Expr::bound(item, ir::Binding::LoopItem, node.span()),
            body: Box::new(inner.block(body)?),
            span: node.span(),
        })
    }

    /// Every statement in a nested block, as one node.
    fn inner(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        let block = node.child_of("block").unwrap_or(node);
        self.block(block)
    }

    /// `AnimatedContent(targetState = v, …) { … }`: the thing inside it, carrying how long it
    /// takes and the value whose change starts it.
    fn moved(
        &self,
        node: Node<'_>,
        call: Node<'_>,
        lambda: Option<Node<'_>>,
    ) -> Result<Element, Diagnostic> {
        let lambda = lambda
            .or_else(|| node.child_of("lambda_literal"))
            .or_else(|| node.find("lambda_literal"));
        // The lambda names what it was handed before it draws anything, so the thing that moves
        // is the first statement that is not that name.
        let inside = lambda
            .and_then(|lambda| lambda.child_of("statements").or(Some(lambda)))
            .and_then(|statements| {
                statements.children().into_iter().find(|child| {
                    !matches!(
                        child.kind(),
                        "lambda_parameters" | "{" | "}" | "->" | "comment"
                    )
                })
            })
            .ok_or_else(|| self.needs(node, "something to draw inside the motion"))?;
        let mut element = self.element(inside)?;
        let arguments: Vec<Node<'_>> = call
            .child_of("value_arguments")
            .map(|values| values.children_of("value_argument"))
            .unwrap_or_default();
        for argument in &arguments {
            let written = argument.text();
            let Some((label, value)) = written.split_once('=') else {
                continue;
            };
            match label.trim() {
                "targetState" => element.attributes.push(Attribute {
                    name: "motion-value".to_owned(),
                    value: self.responsive(*argument)?,
                    span: node.span(),
                }),
                // How long it takes is stated in the spec, as the one value inside the tween,
                // and the curve it follows is the easing beside it.
                "transitionSpec" => {
                    if let Some(duration) = self.tween_duration(value, *argument)? {
                        element.attributes.push(Attribute {
                            name: "motion".to_owned(),
                            value: Responsive::uniform(duration),
                            span: node.span(),
                        });
                    }
                    if let Some(curve) = tween_curve(value) {
                        element.attributes.push(Attribute {
                            name: "curve".to_owned(),
                            value: Responsive::uniform(curve),
                            span: node.span(),
                        });
                    }
                }
                _ => {}
            }
        }
        Ok(element)
    }

    /// How long the motion takes, which is whatever is written inside the `tween(...)`.
    ///
    /// A token names itself; anything else is an expression, because how long a motion takes can
    /// depend on something — whether the person asked for less movement, most of all.
    fn tween_duration(&self, spec: &str, argument: Node<'_>) -> Result<Option<Value>, Diagnostic> {
        let Some(written) = inside_tween(spec) else {
            return Ok(None);
        };
        // How long it takes is the tween's first argument; the curve beside it is read apart.
        if let Some(token) = token_named(first_argument(written)) {
            return Ok(Some(token));
        }
        // The spec is one argument's text, so the expression inside it is found by reading the
        // tree again around what the tween holds.
        let Some(node) = argument
            .find_all("call_expression")
            .into_iter()
            .find(|call| call.text().trim_start().starts_with("tween("))
            .and_then(|tween| tween.find("value_argument"))
        else {
            return Ok(None);
        };
        let held = node
            .find_all("if_expression")
            .into_iter()
            .next()
            .unwrap_or(node);
        Ok(Some(Value::Expr {
            expr: expr::read(held, self.scope, self.path)?,
        }))
    }

    /// One view: its element, its children and its modifier chain.
    pub fn view(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        Ok(IrNode::element(self.element(node)?))
    }

    /// The element a call names.
    fn element(&self, node: Node<'_>) -> Result<Element, Diagnostic> {
        // A call with arguments and a trailing lambda nests the call inside another call
        // expression; one with only a lambda carries both itself.
        let lambda = node
            .child_of("annotated_lambda")
            .and_then(|annotated| annotated.child_of("lambda_literal"));
        let call = node
            .children()
            .into_iter()
            .next()
            .filter(|child| child.kind() == "call_expression")
            .unwrap_or(node);

        let name = call
            .children()
            .into_iter()
            .next()
            .map(|child| child.text().to_owned())
            .ok_or_else(|| self.needs(node, "a view's name"))?;

        // What moves when something changes is written around the thing that moves, so the
        // element is the one inside it and the motion is two attributes on that element.
        if name.trim_start().starts_with("AnimatedContent") {
            return self.moved(node, call, lambda);
        }

        // A call to a declared slot is that slot being drawn. It reads as a component call until
        // the signature is consulted, which is the only thing that can tell them apart.
        let named_slot = self.slots.iter().any(|slot| slot == &name);
        let kind = match primitive_of(&name) {
            Some(primitive) => ElementKind::Primitive { primitive },
            None if named_slot => ElementKind::Primitive {
                primitive: Primitive::Slot,
            },
            None => ElementKind::Component { name: name.clone() },
        };
        let mut element = Element::new(kind, node.span());
        if named_slot {
            element.attributes.push(ir::Attribute::uniform(
                "name",
                ir::Value::Expr {
                    expr: ir::Expr::Text {
                        value: name.clone(),
                        span: node.span(),
                    },
                },
                node.span(),
            ));
        }

        let arguments: Vec<Node<'_>> = call
            .child_of("value_arguments")
            .map(|values| values.children_of("value_argument"))
            .unwrap_or_default();
        for argument in &arguments {
            self.argument(&mut element, *argument, &name)?;
        }

        if let Some(lambda) = lambda {
            let block = lambda.child_of("block").unwrap_or(lambda);
            let within = match element.kind {
                ElementKind::Primitive {
                    primitive: stack @ (Primitive::HStack | Primitive::VStack),
                } => Some(stack),
                _ => None,
            };
            let reader = View { within, ..*self };
            let inner = reader.block(block)?;
            element.children.extend(match inner {
                IrNode::Fragment { children, .. } => children,
                other => vec![other],
            });
        }

        Ok(Self::unboxed_slot(element))
    }

    /// A box holding nothing but a slot is that slot, wearing the box's room: Weft writes a slot
    /// that asks for a share of its row or column that way, since the lambda takes no modifier.
    fn unboxed_slot(element: Element) -> Element {
        let is_box = matches!(
            element.kind,
            ElementKind::Primitive {
                primitive: Primitive::ZStack
            }
        );
        let alone = element.children.len() == 1
            && element.handlers.is_empty()
            && element.overlay.is_none()
            && matches!(
                element.children.first(),
                Some(IrNode::Element { element: inner })
                    if matches!(inner.kind, ElementKind::Primitive { primitive: Primitive::Slot })
                        && inner.attributes.len() == 1
            );
        if !is_box || !alone {
            return element;
        }
        let mut outer = element;
        let Some(IrNode::Element { element: inner }) = outer.children.pop() else {
            unreachable!("checked above");
        };
        let mut slot = *inner;
        slot.attributes.append(&mut outer.attributes);
        slot
    }

    /// One argument, as the attribute, handler, modifier chain or text it stands for.
    fn argument(
        &self,
        element: &mut Element,
        node: Node<'_>,
        name: &str,
    ) -> Result<(), Diagnostic> {
        let children = node.children();
        let labelled = children.len() > 1;
        let label = if labelled {
            children.first().map(|child| child.text().to_owned())
        } else {
            None
        };
        let value = children
            .last()
            .copied()
            .ok_or_else(|| self.needs(node, "a value"))?;

        match label.as_deref() {
            Some("modifier") => self.modifier(element, value)?,
            // `Spacer(Modifier.weight(1f))` names no argument: a chain that starts at `Modifier`
            // is the modifier whatever it was called.
            None if value.text().trim_start().starts_with("Modifier") => {
                self.modifier(element, value)?;
            }
            Some("onClick") => {
                element.handlers.push(ir::Handler {
                    event: "tap".to_owned(),
                    action: self.action(value)?,
                    span: node.span(),
                });
            }
            // A second tap, which a button may answer on its own.
            Some("onDoubleClick") => {
                element.handlers.push(ir::Handler {
                    event: "double-tap".to_owned(),
                    action: self.action(value)?,
                    span: node.span(),
                });
            }
            // A button says unreachable as the one argument that both stops the tap and tells
            // accessibility. Weft writes it as the negation of what the component said, so reading
            // it back takes that negation off again.
            Some("enabled") => {
                let mut value = self.responsive(value)?;
                Self::unnegated(&mut value);
                element.attributes.push(Attribute {
                    name: "disabled".to_owned(),
                    value,
                    span: node.span(),
                });
            }
            // A grid states the same gap on both axes, so the second one says nothing new.
            //
            // Content held at the far end — `Arrangement.Bottom`, or the second argument of a
            // `spacedBy` — is a scroll that opens on its newest line and follows it. Which is
            // what a live room's lane is, and the one thing an arrangement says that is not a gap.
            Some("verticalArrangement" | "horizontalArrangement") => {
                self.arrangement(element, value, node.span())?;
            }
            // An alignment and an image's fit are names from a fixed set. Kotlin spells each as
            // a member of its own enum, and the member is the name.
            Some(
                "horizontalAlignment"
                | "verticalAlignment"
                | "contentAlignment"
                | "fit"
                | "textAlign",
            ) => {
                Self::named_value(element, value, label.as_deref() == Some("fit"), node.span());
            }
            // The arguments whose Weft name is simply another word for the Kotlin one.
            Some(named @ ("style" | "color")) => self.styling(element, named, value, node)?,
            // Weft names weights as `SwiftUI` does, so the Kotlin member comes back to that name.
            Some("fontWeight") => Self::weight(element, node, value),
            Some("columns") => self.columns(element, node, value)?,
            // What a line may do: how many there are, how far apart they sit, their letters too.
            Some(said @ ("lineHeight" | "letterSpacing" | "maxLines")) => {
                let name = match said {
                    "lineHeight" => "line-spacing",
                    "letterSpacing" => "tracking",
                    _ => "line-limit",
                };
                element.attributes.push(Attribute {
                    name: name.to_owned(),
                    value: self.responsive(value)?,
                    span: node.span(),
                });
            }
            Some("contentDescription") if value.text().trim() != "null" => {
                element.a11y.label = Some(self.value(value)?);
            }
            // A description that says nothing, and the overflow that follows every `maxLines`
            // Weft writes: neither adds anything to read back.
            Some("contentDescription" | "overflow") => {}
            None if name == "Text" => {
                element.children.push(IrNode::Text {
                    parts: text_parts(value, self.scope, self.path)?,
                    span: node.span(),
                });
            }
            // A component declares its events as callbacks, so `onGreet =` is a handler.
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
            None => {
                element.attributes.push(Attribute {
                    name: "value".to_owned(),
                    value: self.responsive(value)?,
                    span: node.span(),
                });
            }
        }
        Ok(())
    }

    /// The modifier chain, read innermost first, as attributes.
    fn modifier(&self, element: &mut Element, node: Node<'_>) -> Result<(), Diagnostic> {
        for link in chain(node) {
            match link.name.as_str() {
                // `padding(16.dp)` is every side; `padding(top = 16.dp)` names the sides it
                // sets, and each of those is its own attribute.
                "padding"
                    if link.arguments.iter().any(|node| {
                        node.child_of("value_argument_label").is_some()
                            || node.text().split_once('=').is_some_and(|(name, _)| {
                                matches!(
                                    name.trim(),
                                    "top" | "bottom" | "start" | "end" | "horizontal" | "vertical"
                                )
                            })
                    }) =>
                {
                    self.padding_sides(element, &link)?;
                }
                // Compose names the room the device takes at an edge in a modifier of its own.
                // It is padding by that edge's inset, which is how every other platform says it.
                "statusBarsPadding" | "navigationBarsPadding" => {
                    let (side, edge) = if link.name == "statusBarsPadding" {
                        ("top", "top")
                    } else {
                        ("bottom", "bottom")
                    };
                    element.attributes.push(Attribute {
                        name: format!("padding-{side}"),
                        value: Responsive::uniform(Value::Expr {
                            expr: Expr::Inset {
                                edge: edge.to_owned(),
                                span: link.span,
                            },
                        }),
                        span: link.span,
                    });
                }
                "padding" | "background" | "alpha" | "clip" | "aspectRatio" | "rotate"
                | "scale" => {
                    self.valued(element, &link)?;
                }
                // Compose says unreachable on the gesture itself, as the one argument that both
                // stops the tap and tells accessibility. Weft writes it as the negation of what
                // the source said, so reading it back drops that negation again.
                "clickable" => self.unreachable(element, &link)?,
                "fillMaxWidth" | "widthIn" | "width" | "fillMaxHeight" | "heightIn" | "height" => {
                    self.sized(element, &link)?;
                }
                // Compose has no "no maximum" to hand `widthIn`, so a width that fills only where
                // a condition holds is written as the modifier chosen: `.then(if (c) … else
                // Modifier)`. Weft writes that itself, so Weft reads it back.
                "then" => self.chosen_fill(element, &link)?,
                // A Column that scrolls is Weft's scroll container, not a stack. Which way it
                // scrolls is the modifier's own name; down is the way a scroll goes by default.
                "verticalScroll" | "horizontalScroll" => {
                    element.kind = ElementKind::Primitive {
                        primitive: Primitive::Scroll,
                    };
                    if link.name == "horizontalScroll" {
                        element.attributes.push(Attribute {
                            name: "axis".to_owned(),
                            value: Responsive::uniform(Value::Keyword {
                                keyword: "horizontal".to_owned(),
                            }),
                            span: link.span,
                        });
                    }
                }
                // How far something sits from where the layout put it, on either axis, and the
                // depth under it. Compose takes how far a shadow spreads as an elevation and
                // tints the lights it casts with, and Weft reads the tint back as the colour.
                "offset" => self.labelled(element, &link, &[("x", "nudge-x"), ("y", "nudge-y")])?,
                "shadow" => self.labelled(
                    element,
                    &link,
                    &[("elevation", "shadow-radius"), ("ambientColor", "shadow")],
                )?,
                // A hairline: Compose puts the width first and the colour second.
                "border" => {
                    if let Some(width) = link.arguments.first() {
                        element.attributes.push(Attribute {
                            name: "border-width".to_owned(),
                            value: self.responsive(*width)?,
                            span: link.span,
                        });
                    }
                    if let Some(colour) = link.arguments.get(1) {
                        element.attributes.push(Attribute {
                            name: "border".to_owned(),
                            value: self.responsive(*colour)?,
                            span: link.span,
                        });
                    }
                }
                "weftDashedBorder" => self.dashed(element, &link)?,
                "semantics" => self.semantics(element, &link)?,
                "clearAndSetSemantics" => element.a11y.hidden = true,
                // The platform minimum, which every emitter writes itself.
                // Said by the element rather than by a modifier: a control's minimum, a weight
                // belonging to the row that holds it, and a spacer filling the box it is in,
                // which is what Weft itself writes.
                // A weight is a share of the stack's own axis: `1f` is the fill that every other
                // modifier already says, and any other number is the share a bar is drawn from.
                "weight" => self.weighted(element, &link)?,
                "sizeIn" | "fillMaxSize" => {}
                other => {
                    return Err(Diagnostic::error(Code::UnknownDirective)
                        .message(format!("`.{other}` is not a modifier Weft reads"))
                        .at(self.path, link.span, "here")
                        .help(
                            "the modifiers are padding, background, clip, alpha, rotate, offset, \
                         shadow, fillMaxWidth, \
                             widthIn, width, border, verticalScroll and the semantics ones",
                        ));
                }
            }
        }
        Ok(())
    }

    /// A modifier whose argument is the value of one attribute.
    /// The column count inside a `GridCells.Fixed(4)`.
    fn columns(
        &self,
        element: &mut Element,
        node: Node<'_>,
        value: Node<'_>,
    ) -> Result<(), Diagnostic> {
        let text = value.text();
        // Written either as the platform's own cell count or as that count on its own. A count
        // that varies by width is `weftWidth.pick(...)` inside the cell count, which is a
        // responsive value like any other: reading the text alone lost every class but one.
        let wanted = text
            .trim()
            .split_once('(')
            .map_or(text, |(_, rest)| rest.strip_suffix(')').unwrap_or(rest))
            .trim();
        let inside = Self::holding(value, wanted);
        let inside = if inside.kind() == "value_argument" {
            inside.children().into_iter().next_back().unwrap_or(inside)
        } else {
            inside
        };
        let count = if pick_arguments(inside).is_some() {
            self.responsive(inside)?
        } else {
            let parsed =
                inside.text().trim().parse::<i64>().map_err(|_| {
                    self.needs(value, "a column count, such as `GridCells.Fixed(4)`")
                })?;
            Responsive::uniform(ir::Value::Expr {
                expr: ir::Expr::Int {
                    value: parsed,
                    span: node.span(),
                },
            })
        };
        element.attributes.push(Attribute {
            name: "columns".to_owned(),
            value: count,
            span: node.span(),
        });
        Ok(())
    }

    /// A padding that names its sides, as one attribute per side.
    fn padding_sides(&self, element: &mut Element, link: &Link) -> Result<(), Diagnostic> {
        for argument in &link.arguments {
            // The grammar names the side in a label of its own where it can, and leaves it in the
            // argument's text where it cannot: `top = weftSafeTop` is one node there.
            let written = argument.text();
            let named = argument
                .child_of("value_argument_label")
                .map(|label| label.text().trim().to_owned())
                .or_else(|| {
                    written
                        .split_once('=')
                        .map(|(name, _)| name.trim().to_owned())
                });
            let Some(named) = named else {
                continue;
            };
            let side = match named.as_str() {
                "horizontal" => "x",
                "vertical" => "y",
                "start" => "leading",
                "end" => "trailing",
                other => other,
            }
            .to_owned();
            element.attributes.push(Attribute {
                name: format!("padding-{side}"),
                value: self.responsive(*argument)?,
                span: link.span,
            });
        }
        Ok(())
    }

    /// Every labelled argument of a modifier, as the attribute its label names.
    ///
    /// A label reaches the tree either as a node of its own or as the text before the equals
    /// sign, depending on how the grammar read the line, so both are looked at.
    fn labelled(
        &self,
        element: &mut Element,
        link: &Link,
        names: &[(&str, &str)],
    ) -> Result<(), Diagnostic> {
        for argument in &link.arguments {
            let label = label_of(*argument);
            let Some((_, name)) = names.iter().find(|(said, _)| *said == label) else {
                continue;
            };
            element.attributes.push(Attribute {
                name: (*name).to_owned(),
                value: self.responsive(*argument)?,
                span: link.span,
            });
        }
        Ok(())
    }

    /// `enabled = !(x)` on a gesture, read back as the `x` it was written from.
    ///
    /// Everything else a tap carries — the interaction source it remembers, the indication it
    /// turns off — is how Weft spells a tap at all and says nothing a component wrote.
    fn unreachable(&self, element: &mut Element, link: &Link) -> Result<(), Diagnostic> {
        let Some(argument) = link
            .arguments
            .iter()
            .find(|node| node.text().trim_start().starts_with("enabled"))
        else {
            return Ok(());
        };
        let mut value = self.responsive(*argument)?;
        Self::unnegated(&mut value);
        element.attributes.push(Attribute {
            name: "disabled".to_owned(),
            value,
            span: link.span,
        });
        Ok(())
    }

    /// The negation Weft puts in front of `enabled` is Weft's own, not the component's, so it
    /// comes back off when the file is read.
    fn unnegated(value: &mut Responsive<Value>) {
        for one in value.values_mut() {
            if let Value::Expr {
                expr:
                    Expr::Unary {
                        op: ir::UnaryOp::Not,
                        operand,
                        ..
                    },
            } = one
            {
                *one = Value::Expr {
                    expr: (**operand).clone(),
                };
            }
        }
    }

    fn valued(&self, element: &mut Element, link: &Link) -> Result<(), Diagnostic> {
        let said = link.arguments.first().map_or("", |node| node.text());
        let name = match link.name.as_str() {
            "alpha" => "opacity",
            // Rounded at one end only names which end, and names both of that end's corners with
            // the same value; the first of them says the whole of it.
            "clip" if said.contains("topStart") => "radius-top",
            "clip" if said.contains("bottomStart") => "radius-bottom",
            "clip" => "radius",
            "aspectRatio" => "aspect",
            "rotate" => "rotation",
            other => other,
        };
        // A shape's radius rides one argument deeper than the shape itself.
        let argument = if link.name == "clip" {
            link.arguments
                .first()
                .and_then(|node| node.inner("value_argument"))
        } else {
            link.arguments.first().copied()
        };
        if let Some(argument) = argument {
            element.attributes.push(Attribute {
                name: name.to_owned(),
                value: self.responsive(argument)?,
                span: link.span,
            });
        }
        Ok(())
    }

    /// A name from a fixed set, which Kotlin spells as a member of its own enum. The cross-axis
    /// centre is what Weft writes when a source says nothing about alignment, so reading it back
    /// must not add an attribute the source never had.
    fn named_value(element: &mut Element, value: Node<'_>, fit: bool, span: diag::Span) {
        let keyword = value.text().trim().rsplit('.').next().unwrap_or_default();
        if !fit && matches!(keyword, "CenterHorizontally" | "CenterVertically") {
            return;
        }
        element.attributes.push(Attribute::uniform(
            if fit { "fit" } else { "align" },
            Value::Keyword {
                keyword: lower(Self::alignment_word(keyword)),
            },
            span,
        ));
    }

    /// Compose names the same alignment differently on each axis, so the axis is dropped and the
    /// word Weft knows is what comes back.
    fn alignment_word(keyword: &str) -> &str {
        match keyword {
            "Start" | "CenterStart" => "leading",
            "End" | "CenterEnd" => "trailing",
            "CenterHorizontally" | "CenterVertically" => "center",
            other => other,
        }
    }

    /// `.then` carries exactly one thing Weft writes, and anything else in it is a modifier chain
    /// built by hand that no arrangement can hold.
    fn not_a_chosen_fill(&self, span: diag::Span) -> Diagnostic {
        Diagnostic::error(Code::UnknownDirective)
            .message("`.then` reads as a width that fills only where a condition holds")
            .at(self.path, span, "here")
            .help(
                "Weft writes `.then(if (c) Modifier.fillMaxWidth() else Modifier)` for a width \
                 said with a condition; anything else in a `.then` is a chain Weft does not read",
            )
    }

    /// A width that fills only where a condition holds, said as the modifier chosen:
    /// `.then(if (even) Modifier.fillMaxWidth() else Modifier)`. Which axis it is comes from the
    /// modifier inside the condition, and the condition itself is the width's own.
    fn chosen_fill(&self, element: &mut Element, link: &Link) -> Result<(), Diagnostic> {
        let Some(argument) = link.arguments.first() else {
            return Err(self.not_a_chosen_fill(link.span));
        };
        let text = argument.text();
        let axis = if text.contains("fillMaxHeight") {
            "height"
        } else if text.contains("fillMaxWidth") {
            "width"
        } else {
            return Err(self.not_a_chosen_fill(link.span));
        };
        let Some(asked) = argument
            .find("if_expression")
            .or_else(|| argument.child_of("if_expression"))
            .and_then(|held| {
                held.field("condition")
                    .or_else(|| held.children().into_iter().next())
            })
        else {
            return Err(self.not_a_chosen_fill(link.span));
        };
        element.attributes.push(Attribute::uniform(
            axis,
            Value::Width {
                width: Width::FillWhen {
                    when: Box::new(expr::read(asked, self.scope, self.path)?),
                },
            },
            link.span,
        ));
        Ok(())
    }

    /// A modifier that sets how wide or how tall the element draws.
    fn sized(&self, element: &mut Element, link: &Link) -> Result<(), Diagnostic> {
        let first = link.arguments.first().and_then(|n| number(*n));
        let name = link.name.as_str();
        // `fillMaxHeight` capitalises it and `heightIn` does not, so the test is on the word
        // however it is written: looking only for the capital read `heightIn` as a width, and a
        // panel capped in height was capped across instead.
        let axis = if name.to_ascii_lowercase().contains("height") {
            "height"
        } else {
            "width"
        };
        // `.fillMaxWidth()` fills the parent; `.fillMaxWidth(0.4f)` takes a share of it, which is
        // its own attribute. Reading both as a fill lost the share a progress bar is drawn from.
        if matches!(name, "fillMaxWidth" | "fillMaxHeight")
            && let Some(share) = link.arguments.first()
        {
            let axis = if axis == "height" {
                "height-share"
            } else {
                "width-share"
            };
            element.attributes.push(Attribute::uniform(
                axis,
                Value::Expr {
                    expr: self.share(*share)?,
                },
                link.span,
            ));
            return Ok(());
        }
        let width = match name {
            "fillMaxWidth" | "fillMaxHeight" => Width::Fill,
            // A limit is a literal where one was written, and otherwise one worked out while
            // drawing: a panel that may take two thirds of the screen knows that number only once
            // the screen is there.
            "widthIn" | "heightIn" => match first {
                Some(limit) => Width::Max { limit },
                None => Width::GivenMax {
                    value: Box::new(self.told(link)?),
                },
            },
            // A literal stays a literal, because a fixed size is checked against a phone-only
            // design and a size worked out while drawing cannot be. Anything else is the value
            // itself, read without the `.dp` the platform needed.
            _ => match first {
                Some(value) => Width::Fixed { value },
                None => Width::Given {
                    value: Box::new(self.told(link)?),
                },
            },
        };
        element
            .attributes
            .push(Attribute::uniform(axis, Value::Width { width }, link.span));
        Ok(())
    }

    /// What a size was given, where it is worked out rather than written: the value inside the
    /// `.dp` the platform needed.
    fn told(&self, link: &Link) -> Result<ir::Expr, Diagnostic> {
        let argument = link.arguments.first().copied().ok_or_else(|| {
            Diagnostic::error(Code::UnknownDirective)
                .message("this size says nothing")
                .at(self.path, link.span, "here")
                .help("write how wide or how tall, such as `.width(16.dp)`")
        })?;
        let written = argument.text();
        let written = written.trim();
        let wanted = unwrapped(written.strip_suffix(".dp").unwrap_or(written).trim());
        expr::read(Self::holding(argument, wanted), self.scope, self.path)
    }

    /// The share inside a `.fillMaxWidth(...)`. Compose takes a `Float`, so the share is written
    /// either as a literal with its suffix or as the value it came from, converted.
    /// `.weight(x)`: a share of the row or column the element is a child of, read as the share
    /// attribute along that axis. A whole weight says nothing a fill does not.
    fn weighted(&self, element: &mut Element, link: &Link<'_>) -> Result<(), Diagnostic> {
        let Some(argument) = link.arguments.first().copied() else {
            return Ok(());
        };
        let text = argument
            .text()
            .trim()
            .trim_end_matches('f')
            .trim()
            .to_owned();
        if text == "1" || text == "1.0" {
            return Ok(());
        }
        let axis = match self.within {
            Some(Primitive::VStack) => "height-share",
            _ => "width-share",
        };
        element.attributes.push(Attribute::uniform(
            axis,
            Value::Expr {
                expr: self.share(argument)?,
            },
            link.span,
        ));
        Ok(())
    }

    fn share(&self, node: Node<'_>) -> Result<ir::Expr, Diagnostic> {
        let text = node.text().trim();
        if let Some(number) = text
            .strip_suffix('f')
            .and_then(|rest| rest.parse::<f64>().ok())
        {
            return Ok(ir::Expr::Number {
                value: number,
                span: node.span(),
            });
        }
        // Anything else is the value it came from, converted. The conversion is Compose's, not
        // the component's, so what is read back is the value inside it.
        let converted = text.strip_suffix(".toFloat()").unwrap_or(text).trim();
        let wanted = unwrapped(converted);
        // A value the conversion wrapped in brackets is held by the node those brackets are on,
        // which is the one to read when nothing inside it is written exactly that way.
        let held = Self::holding(node, wanted);
        let held = if held.text().trim() == text {
            Self::holding(node, converted)
        } else {
            held
        };
        expr::read(held, self.scope, self.path)
    }

    /// The innermost node whose text is `wanted`, so a value wrapped in a conversion the platform
    /// needed is read as the value rather than as the wrapping.
    fn holding<'t>(node: Node<'t>, wanted: &str) -> Node<'t> {
        // The brackets a conversion needed around the value are the platform's, not the
        // component's, so a node is the one wanted whether or not it still wears them.
        let here = node.text().trim();
        if here == wanted {
            return node;
        }
        for child in node.children() {
            if child.text().contains(wanted) {
                return Self::holding(child, wanted);
            }
        }
        node
    }

    /// An edge drawn in dashes, which Compose draws rather than sets: the width, the colour, the
    /// corner it follows and how long each dash is.
    ///
    /// The corner is the element's own, which the clip around it has already said, so that
    /// argument says nothing new here.
    fn dashed(&self, element: &mut Element, link: &Link) -> Result<(), Diagnostic> {
        for (at, name) in [(0, "border-width"), (1, "border"), (3, "border-dash")] {
            let Some(argument) = link.arguments.get(at) else {
                continue;
            };
            element.attributes.push(Attribute {
                name: name.to_owned(),
                value: self.responsive(*argument)?,
                span: link.span,
            });
        }
        Ok(())
    }

    /// The accessibility properties a `semantics` block sets.
    fn semantics(&self, element: &mut Element, link: &Link) -> Result<(), Diagnostic> {
        if link
            .arguments
            .iter()
            .any(|node| node.text().contains("mergeDescendants"))
        {
            element.a11y.merge_children = true;
        }
        // The properties ride in the trailing lambda, not in the arguments: the description is
        // an assignment, and the hint is the label on the click action.
        let Some(lambda) = link.lambda else {
            return Ok(());
        };
        for assignment in lambda.find_all("assignment") {
            let said = assignment.text();
            let said = said.trim_start();
            // Compose says what a thing is called with a description and what it reads as right
            // now with a state: a dial's name once, and its figure every time it moves.
            let field = if said.starts_with("contentDescription") {
                "label"
            } else if said.starts_with("stateDescription") {
                "value"
            } else if said.starts_with("selected") {
                "selected"
            } else if said.starts_with("traversalIndex") {
                "order"
            } else {
                continue;
            };
            if let Some(value) = assignment.children().into_iter().next_back() {
                let read = self.value(value)?;
                match field {
                    "label" => element.a11y.label = Some(read),
                    "value" => element.a11y.value = Some(read),
                    "order" => element.a11y.order = Some(read),
                    _ => element.a11y.selected = Some(read),
                }
            }
        }
        for call in lambda.find_all("call_expression") {
            let name = call
                .children()
                .into_iter()
                .next()
                .map(|child| child.text().trim().to_owned())
                .unwrap_or_default();
            // A heading is the one trait a semantics block sets by a call with nothing in it.
            if name == "heading" {
                element.a11y.heading = true;
                continue;
            }
            if name != "onClick" {
                continue;
            }
            let labelled = call
                .child_of("value_arguments")
                .map(|values| values.children_of("value_argument"))
                .unwrap_or_default()
                .into_iter()
                .find(|argument| argument.text().trim_start().starts_with("label"));
            if let Some(argument) = labelled {
                element.a11y.hint = Some(self.value(argument)?);
            }
        }
        Ok(())
    }

    /// The action a handler lambda stands for.
    fn action(&self, node: Node<'_>) -> Result<Action, Diagnostic> {
        let text = node
            .text()
            .trim()
            .trim_start_matches('{')
            .trim_end_matches('}')
            .trim();
        // `expanded = !expanded` is how Weft writes a toggle.
        if let Some((name, value)) = text.split_once('=')
            && value.trim() == format!("!{}", name.trim())
        {
            return Ok(Action::ToggleState {
                name: name.trim().to_owned(),
            });
        }
        let block = node.child_of("block").unwrap_or(node);
        if let Some(assignment) = block.find("assignment") {
            let children = assignment.children();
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
        if let Some(call) = block.find("call_expression") {
            let name = call
                .children()
                .into_iter()
                .next()
                .map(|child| child.text().to_owned())
                .unwrap_or_default();
            let arguments: Vec<Node<'_>> = call
                .child_of("value_arguments")
                .map(|values| values.children_of("value_argument"))
                .unwrap_or_default();
            let mut args = Vec::new();
            for argument in arguments {
                args.push(expr::read(argument, self.scope, self.path)?);
            }
            return Ok(Action::Emit {
                event: event_of(&name),
                args,
            });
        }
        Err(self.needs(node, "a handler that reports an event or changes state"))
    }

    /// One attribute's value, which may be a different value at each width class.
    ///
    /// `weftWidth.pick(compact = a, expanded = b)` is the spelling every emitter writes and every
    /// reader reads, so a responsive value survives a round trip through any of the three.
    /// What a text is drawn with: the style it takes, or the colour it is drawn in.
    fn styling(
        &self,
        element: &mut Element,
        named: &str,
        value: Node<'_>,
        node: Node<'_>,
    ) -> Result<(), Diagnostic> {
        if named == "style" && Self::lined_digits(element, value, node.span()) {
            return Ok(());
        }
        let name = if named == "style" {
            "type"
        } else {
            "foreground"
        };
        element.attributes.push(Attribute {
            name: name.to_owned(),
            value: self.responsive(value)?,
            span: node.span(),
        });
        Ok(())
    }

    /// Digits held to one width, which this target says as a feature of the face: the style is
    /// what it was before the copy, and the feature is the word on its own. Nothing, and nothing
    /// written, where the style says no such thing.
    fn lined_digits(element: &mut Element, value: Node<'_>, span: diag::Span) -> bool {
        let Some((group, rest)) = value
            .text()
            .contains("fontFeatureSettings")
            .then(|| value.text().split(".copy(").next().map(str::trim))
            .flatten()
            .and_then(|plain| plain.split_once('.'))
        else {
            return false;
        };
        let Some(kind) = expr::token_group(group) else {
            return false;
        };
        element.attributes.push(Attribute::uniform(
            "type",
            ir::Value::Token {
                token: ir::TokenRef::new(kind, rest.to_owned()),
            },
            span,
        ));
        element.attributes.push(Attribute::uniform(
            "digits",
            ir::Value::Keyword {
                keyword: "lined".to_owned(),
            },
            span,
        ));
        true
    }

    fn responsive(&self, node: Node<'_>) -> Result<Responsive<Value>, Diagnostic> {
        let inner = if node.kind() == "value_argument" {
            node.children().into_iter().next_back().unwrap_or(node)
        } else {
            node
        };
        let Some(arguments) = pick_arguments(inner) else {
            return Ok(Responsive::uniform(self.value(node)?));
        };
        let mut out: Responsive<Value> = Responsive::default();
        for argument in arguments {
            let children = argument.children();
            let label = children
                .first()
                .map(|child| child.text().trim().to_owned())
                .filter(|_| children.len() > 1)
                .ok_or_else(|| self.needs(argument, "a width class, such as `compact =`"))?;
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

    /// `when (weftWidth) { … }`, which draws a different tree at each width.
    ///
    /// The arms inherit upward, so the `else` an emitter writes holds the largest arm again and
    /// says nothing new. Reading it back would double that arm, so it is read only when it is the
    /// whole switch.
    fn adaptive(&self, node: Node<'_>) -> Result<IrNode, Diagnostic> {
        let subject = node
            .child_of("when_subject")
            .map(|subject| {
                subject
                    .text()
                    .trim()
                    .trim_start_matches('(')
                    .trim_end_matches(')')
                    .trim()
                    .to_owned()
            })
            .unwrap_or_default();
        let by_window = match subject.as_str() {
            "weftWidth" => false,
            "weftWindowWidth" => true,
            other => {
                return Err(Diagnostic::error(Code::UnsupportedStatement)
                    .message(format!("`when ({other})` is not something Weft reads"))
                    .at(self.path, node.span(), "here")
                    .help(
                        "a `when` in a Weft component is over `weftWidth`, or `weftWindowWidth` \
                         to read the window rather than the space the parent gives",
                    ));
            }
        };

        let mut arms: Responsive<IrNode> = Responsive::default();
        let mut fallback: Option<IrNode> = None;
        for entry in node.children_of("when_entry") {
            let body = entry.child_of("block").unwrap_or(entry);
            let pattern = entry
                .children()
                .into_iter()
                .find(|child| child.kind() == "navigation_expression");
            let Some(pattern) = pattern else {
                fallback = Some(self.block(body)?);
                continue;
            };
            let written = pattern.text().trim().rsplit('.').next().unwrap_or_default();
            let class = written
                .to_lowercase()
                .parse::<WidthClass>()
                .map_err(|error| {
                    Diagnostic::error(Code::UnknownWidthClass)
                        .message(error.to_string())
                        .at(self.path, pattern.span(), "here")
                        .help("the classes are compact, medium, expanded, large and xlarge")
                })?;
            arms.insert(class, self.block(body)?);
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

    /// One value, read as a token where it is one.
    fn value(&self, node: Node<'_>) -> Result<Value, Diagnostic> {
        let inner = if node.kind() == "value_argument" {
            node.children()
                .into_iter()
                .next_back()
                .ok_or_else(|| self.needs(node, "a value"))?
        } else {
            node
        };
        // Compose takes a `Float` where Weft carries a number, so a value reaching one of those
        // is written converted. The conversion is Compose's, not the component's, so the value
        // read back is the one inside it.
        let inner = match inner.text().trim().strip_suffix(".toFloat()") {
            Some(converted) => {
                let held = Self::holding(inner, unwrapped(converted.trim()));
                if held.text().trim() == inner.text().trim() {
                    Self::holding(inner, converted.trim())
                } else {
                    held
                }
            }
            None => inner,
        };
        // A `.dp` suffix is a length written in place rather than a token.
        let text = inner.text().trim();
        if let Some(number) = text.strip_suffix(".dp") {
            // A whole number of units stays whole, the way every other language reads it.
            if let Ok(value) = number.parse::<i64>() {
                return Ok(Value::Expr {
                    expr: Expr::Int {
                        value,
                        span: inner.span(),
                    },
                });
            }
            if let Ok(value) = number.parse::<f64>() {
                return Ok(Value::Expr {
                    expr: Expr::Number {
                        value,
                        span: inner.span(),
                    },
                });
            }
        }
        let expr = expr::read(inner, self.scope, self.path)?;
        Ok(match expr {
            Expr::Token { token, .. } => Value::Token { token },
            Expr::Text { value, .. } if is_keyword(&value) => Value::Keyword { keyword: value },
            other => Value::Expr { expr: other },
        })
    }

    fn needs(&self, node: Node<'_>, what: &str) -> Diagnostic {
        read_tree::outside_subset(self.path, node.span(), node.text().trim(), what)
    }
}

/// Whether a string is one of the names Weft treats as a keyword rather than as text.
fn is_keyword(value: &str) -> bool {
    matches!(
        value,
        "small"
            | "medium"
            | "large"
            | "fill"
            | "fit"
            | "center"
            | "start"
            | "end"
            | "top"
            | "bottom"
    )
}

/// The primitive a Compose component name stands for.
fn primitive_of(name: &str) -> Option<Primitive> {
    Some(match name {
        "Column" => Primitive::VStack,
        "Row" => Primitive::HStack,
        "Box" => Primitive::ZStack,
        "Text" => Primitive::Text,
        "WeftImage" | "Image" => Primitive::Image,
        "Button" => Primitive::Button,
        "LazyColumn" | "LazyRow" => Primitive::List,
        "Spacer" => Primitive::Spacer,
        "HorizontalDivider" | "Divider" => Primitive::Divider,
        "CircularProgressIndicator" | "WeftProgress" => Primitive::Progress,
        "FlowRow" | "WeftFlow" => Primitive::Flow,
        // Where a caller's children are drawn. Compose spells it as calling the parameter, and
        // Weft writes `content()`, so both read back as the slot they are.
        "Slot" | "content" => Primitive::Slot,
        "LazyVerticalGrid" => Primitive::Grid,
        _ => return None,
    })
}

/// Whether an argument's name is an event: `onGreet` is, `onboarding` is not.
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
    Some(
        node.child_of("value_arguments")
            .map(|values| values.children_of("value_argument"))
            .unwrap_or_default(),
    )
}

/// Whether a statement walks a list. What it is called comes before its lambda, so a container
/// holding a walk is not itself one.
fn is_each(node: Node<'_>) -> bool {
    let text = node.text();
    let head = text.split('{').next().unwrap_or_default().trim_end();
    head.starts_with("items(") || head.starts_with("itemsIndexed(") || head.ends_with(".forEach")
}

/// Whether a statement is a lazy grid's `item { … }`, the wrapper every cell rides in.
fn is_item(node: Node<'_>) -> bool {
    let text = node.text();
    let head = text.split('{').next().unwrap_or_default().trim_end();
    head == "item" || head == "item()"
}

/// One modifier in a chain.
struct Link<'a> {
    name: String,
    arguments: Vec<Node<'a>>,
    /// The trailing lambda, which `semantics` carries its properties in.
    lambda: Option<Node<'a>>,
    span: diag::Span,
}

/// A modifier chain, innermost first.
fn chain(node: Node<'_>) -> Vec<Link<'_>> {
    let mut out = Vec::new();
    let mut current = node;
    let mut trailing: Option<Node<'_>> = None;
    loop {
        if current.kind() != "call_expression" {
            break;
        }
        let children = current.children();
        let Some(target) = children.first().copied() else {
            break;
        };
        // A call that takes arguments and a trailing lambda — `.semantics(mergeDescendants =
        // true) { ... }` — is a call around a call, the lambda on the outer one. Reading it as
        // anything else stopped at the first such link and lost every modifier under it, so a
        // label written this way never reached the component at all.
        if target.kind() == "call_expression"
            && let Some(lambda) = current.child_of("annotated_lambda")
        {
            trailing = Some(lambda);
            current = target;
            continue;
        }
        if target.kind() != "navigation_expression" {
            break;
        }
        let inner = target.children();
        let (Some(receiver), Some(name)) = (inner.first().copied(), inner.last().copied()) else {
            break;
        };
        let arguments = current
            .child_of("value_arguments")
            .map(|values| values.children_of("value_argument"))
            .unwrap_or_default();
        out.push(Link {
            name: name.text().to_owned(),
            arguments,
            lambda: current.child_of("annotated_lambda").or(trailing.take()),
            span: current.span(),
        });
        current = receiver;
    }
    // A chain with no arguments, such as `.fillMaxWidth()`, still ends at a navigation.
    if current.kind() == "navigation_expression" {
        let inner = current.children();
        if let Some(name) = inner.last() {
            out.push(Link {
                name: name.text().to_owned(),
                arguments: Vec::new(),
                lambda: None,
                span: current.span(),
            });
        }
    }
    out.reverse();
    out
}

/// The event a lambda name stands for: `onLike` is `like`.
fn event_of(name: &str) -> String {
    lower(name.strip_prefix("on").unwrap_or(name))
}

/// The same name with a lowercase first letter.
fn lower(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => name.to_owned(),
    }
}

/// A number written with a unit suffix.
fn number(node: Node<'_>) -> Option<f64> {
    let text = node.text();
    // A labelled argument carries its label, as in `max = 320.dp`; the number is the value.
    let text = text.rsplit('=').next().unwrap_or(text);
    text.trim()
        .trim_end_matches(".dp")
        .trim_end_matches('f')
        .parse()
        .ok()
}

/// One piece of text, which may be an interpolation.
fn text_parts(
    node: Node<'_>,
    scope: &Scope,
    path: &std::path::Path,
) -> Result<Vec<TextPart>, Diagnostic> {
    if node.kind() != "string_literal" {
        return Ok(vec![TextPart::Interpolation {
            expr: expr::read(node, scope, path)?,
        }]);
    }
    // A template holds its literal runs and its interpolations in the order they were written,
    // and text that mixes them is the ordinary case: "Hello ${name}, welcome".
    let mut parts = Vec::new();
    for child in node.children() {
        match child.kind() {
            "string_content" => parts.push(TextPart::Literal {
                text: child.text().to_owned(),
            }),
            "interpolation" | "interpolated_expression" | "interpolated_identifier" => {
                let Some(inner) = expr::interpolation(child) else {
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

impl View<'_> {
    /// A `FontWeight` member, as the weight name Weft writes.
    fn weight(element: &mut Element, node: Node<'_>, value: Node<'_>) {
        let written = value.text();
        let text = written.trim();
        // A weight that depends on a value: `if (quiet) FontWeight.Normal else FontWeight.Bold`,
        // which is a choice between two names rather than one name.
        let value = if let Some(chosen) = Self::chosen_weight(text, node.span()) {
            ir::Responsive::uniform(ir::Value::Expr { expr: chosen })
        } else {
            let member = text.rsplit('.').next().unwrap_or("").to_owned();
            ir::Responsive::uniform(ir::Value::Keyword {
                keyword: weft_weight(&member).to_owned(),
            })
        };
        element.attributes.push(Attribute {
            name: "weight".to_owned(),
            value,
            span: node.span(),
        });
    }

    /// `if (c) FontWeight.A else FontWeight.B`, read as a choice between two names. Nothing where
    /// the text is one weight, which is every other weight written.
    fn chosen_weight(text: &str, span: diag::Span) -> Option<Expr> {
        let rest = text.strip_prefix("if")?.trim_start().strip_prefix('(')?;
        let (condition, rest) = rest.split_once(')')?;
        let (then, otherwise) = rest.split_once(" else ")?;
        let name = |written: &str| Expr::Keyword {
            keyword: weft_weight(written.trim().rsplit('.').next().unwrap_or("")).to_owned(),
            span,
        };
        Some(Expr::Conditional {
            condition: Box::new(Expr::Ref {
                binding: ir::Binding::Prop,
                name: condition.trim().to_owned(),
                path: Vec::new(),
                span,
            }),
            then: Box::new(name(then)),
            otherwise: Box::new(name(otherwise)),
            span,
        })
    }
}

/// The weight name Weft uses for a Compose `FontWeight` member.
fn weft_weight(member: &str) -> &'static str {
    match member {
        "Thin" => "thin",
        "ExtraLight" => "ultraLight",
        "Light" => "light",
        "Medium" => "medium",
        "SemiBold" => "semibold",
        "Bold" => "bold",
        "ExtraBold" => "heavy",
        "Black" => "black",
        _ => "regular",
    }
}

/// An argument's label, however the grammar carried it.
fn label_of(node: Node<'_>) -> String {
    if let Some(label) = node.child_of("value_argument_label") {
        return label.text().trim().to_owned();
    }
    node.text()
        .split_once('=')
        .map(|(name, _)| name.trim().to_owned())
        .unwrap_or_default()
}

/// What a `tween(...)` holds, with the brackets and any conversion around it taken off.
fn inside_tween(spec: &str) -> Option<&str> {
    let at = spec.find("tween(")? + "tween(".len();
    let rest = &spec[at..];
    // A value inside the tween may itself hold brackets, so the closing one is the one that
    // brings the depth back to nothing rather than the first one written.
    let mut depth = 0usize;
    let end = rest.char_indices().find_map(|(at, held)| match held {
        '(' => {
            depth += 1;
            None
        }
        ')' if depth == 0 => Some(at),
        ')' => {
            depth -= 1;
            None
        }
        _ => None,
    })?;
    let written = rest[..end].trim();
    let written = written.strip_suffix(".toInt()").unwrap_or(written);
    Some(unwrapped(written.trim()))
}

/// One layer of brackets taken off, where they wrap the whole of what is written.
fn unwrapped(written: &str) -> &str {
    let Some(inner) = written
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
    else {
        return written;
    };
    let mut depth = 0i32;
    for held in inner.chars() {
        match held {
            '(' => depth += 1,
            ')' if depth == 0 => return written,
            ')' => depth -= 1,
            _ => {}
        }
    }
    unwrapped(inner.trim())
}

/// A design token written as `WeftDuration.settle`, where that is the whole of it.
/// The first of a call's arguments, where a call carries more than one.
fn first_argument(written: &str) -> &str {
    let mut depth = 0usize;
    for (at, held) in written.char_indices() {
        match held {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => return written[..at].trim(),
            _ => {}
        }
    }
    written.trim()
}

/// The curve a tween follows, where it names one of the design's own: `easing = WeftCurve.brisk`.
/// The one set every target carries (`WeftEase`) is not a token, so it reads as no curve at all
/// and every target writes its own name for it.
fn tween_curve(spec: &str) -> Option<Value> {
    let inside = inside_tween(spec)?;
    let at = inside.find("easing")?;
    let written = inside[at..].split_once('=')?.1;
    let named = written.split([',', ')']).next()?.trim();
    token_named(named)
}

fn token_named(written: &str) -> Option<Value> {
    let (group, name) = written.split_once('.')?;
    if name.contains(['.', ' ', '(']) {
        return None;
    }
    let kind = group.strip_prefix("Weft").and_then(|suffix| {
        ir::TokenKind::ALL
            .into_iter()
            .find(|kind| suffix.eq_ignore_ascii_case(kind.prefix()))
    })?;
    Some(Value::Token {
        token: ir::TokenRef::new(kind, name.to_owned()),
    })
}
