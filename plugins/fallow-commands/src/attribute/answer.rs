//! What `/attribute` is asked and what it answers.

use orewyn::players::ModifierOperation;
use orewyn::prelude::*;

/// What `/attribute` asks or changes. A `scale` multiplies the result, not the message.
#[derive(Debug, Clone, Copy)]
pub enum AttributeRequest<'a> {
    /// `get`: the value with its modifiers.
    Value {
        /// The scale of the result.
        scale: f64,
    },
    /// `base get`.
    Base {
        /// The scale of the result.
        scale: f64,
    },
    /// `base set`.
    SetBase(f64),
    /// `base reset`.
    ResetBase,
    /// `modifier add`.
    Add {
        /// The `namespace:path` of the modifier.
        id: &'a str,
        /// Its amount.
        amount: f64,
        /// How it applies.
        operation: ModifierOperation,
    },
    /// `modifier remove`.
    Remove {
        /// The `namespace:path` of the modifier.
        id: &'a str,
    },
    /// `modifier value get`.
    Modifier {
        /// The `namespace:path` of the modifier.
        id: &'a str,
        /// The scale of the result.
        scale: f64,
    },
}

/// What a request answers.
#[derive(Debug, Clone)]
pub struct AttributeAnswer {
    /// Vanilla's message.
    pub said: Text,
    /// What `execute store` reads.
    pub result: i32,
    /// Whether something changed, which operators and the log hear of.
    pub changed: bool,
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "vanilla cuts the scaled value to an int"
)]
pub(super) fn told(value: f64, scale: f64, said: Text) -> AttributeAnswer {
    AttributeAnswer {
        said,
        result: (value * scale) as i32,
        changed: false,
    }
}

pub(super) fn changed(said: Text) -> AttributeAnswer {
    AttributeAnswer {
        said,
        result: 1,
        changed: true,
    }
}
