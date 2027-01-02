//! The data a component is drawn with while it is being looked at.
//!
//! A component declares what it takes and nothing about what it will be given, which is what lets
//! one definition serve every screen that calls it. Looking at one means choosing values for a
//! moment: a name, a count, three rows. Those values are the only thing a preview invents, and it
//! says so — a value nobody chose is an unknown rather than a plausible stand-in, because a
//! plausible stand-in is how a preview comes to disagree with the app and nobody notices.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One value a component is given, in the shape the IR's own types describe.
///
/// The variants are the types a component may declare, and nothing else: there is no value here
/// that a component could not have asked for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Given {
    /// Words.
    Text(String),
    /// A count of things.
    Whole(i64),
    /// A measurement or a share.
    Number(f64),
    /// Yes or no.
    Bool(bool),
    /// A list of them, which is what a loop walks.
    List(Vec<Given>),
    /// A model: named fields, each a value of its own.
    Record(BTreeMap<String, Given>),
    /// Nothing, for a value a component says may be absent.
    Nothing,
    /// A token the design named, for a property whose default is one: a colour, a length, a text
    /// style. Standing a number in for one drew a component nobody wrote.
    Token(ir::TokenRef),
}

impl Given {
    /// What this reads as where something wants words.
    #[must_use]
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// What this reads as where something wants a number, counting a whole as one.
    #[must_use]
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            #[expect(
                clippy::cast_precision_loss,
                reason = "a count a component declares is small enough to say exactly"
            )]
            Self::Whole(value) => Some(*value as f64),
            _ => None,
        }
    }

    /// What this reads as where something wants yes or no.
    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    /// The items, where this is a list.
    #[must_use]
    pub fn as_list(&self) -> Option<&[Given]> {
        match self {
            Self::List(items) => Some(items),
            _ => None,
        }
    }

    /// One field of a model, where this is one.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&Given> {
        match self {
            Self::Record(fields) => fields.get(name),
            _ => None,
        }
    }

    /// Whether this is the absence a component said was possible.
    #[must_use]
    pub const fn is_nothing(&self) -> bool {
        matches!(self, Self::Nothing)
    }
}

/// Every value a component is given, by the name it declared.
///
/// A name with nothing against it is not an error and not a guess: whatever reads it becomes an
/// unknown in the scene, and the report says which name it was.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Fixture {
    /// The values, by the name the component declared.
    pub values: BTreeMap<String, Given>,
}

impl Fixture {
    /// A fixture with nothing in it, which draws a component entirely out of unknowns.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same fixture with one more value in it.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, value: Given) -> Self {
        self.values.insert(name.into(), value);
        self
    }

    /// What one name holds, where it holds anything.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Given> {
        self.values.get(name)
    }
}
