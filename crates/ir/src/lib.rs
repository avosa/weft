//! The Weft intermediate representation.
//!
//! One typed, versioned, JSON-serialisable view tree, independent of every authoring language.
//! Readers produce it, passes annotate it, emitters write from it, and tools read it. Publishing
//! the schema lets another team write an emitter without touching the compiler.

mod component;
pub mod contract;
mod expr;
mod node;
mod schema;
mod target;
mod theme;
mod ty;
mod width;

pub use component::{Component, Computed, Event, Import, Param, Prop, State};
pub use contract::{
    Accessibility as ContractAccessibility, Axis, Colour, Contract, Edges, Geometry, Holding,
    Interaction, Measured, Motion, Shadows, Size as ContractSize, Spacing, State as ContractState,
};
pub use expr::{BinaryOp, Binding, Builtin, Expr, Turning, UnaryOp};
pub use node::{
    Accessibility, Action, Attribute, Branch, Element, ElementKind, Handler, Node, Overlay,
    Primitive, TextPart, Value, Width, draws_optional, draws_plain_text, placement,
};
pub use schema::{Document, IR_VERSION, MIGRATIONS, Migration, migrate_with, read};
pub use target::{BadIdentifier, Language, Target};
pub use theme::{Theme, Themed, UnknownTheme};
pub use ty::{TokenKind, TokenRef, Type};
pub use width::{Responsive, UnknownWidthClass, WidthClass};
