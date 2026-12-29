//! Who a `/scoreboard players` command means and what it does with them.

use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// Who a command means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picked {
    /// What the scoreboard knows them by: a player's name, an entity's UUID or any word.
    pub holder: String,
    /// What a message calls them.
    pub called: String,
}

impl Picked {
    /// An entity that a selector found: a player by name, and any other by its UUID,
    /// which a message calls by its type.
    ///
    /// # Errors
    ///
    /// When the player left or a permission is missing.
    pub fn of(ctx: &Ctx, entity: &Entity) -> Result<Self, Error> {
        Ok(match entity.player {
            Some(player) => Self::named(&ctx.player_name(player)?),
            None => Self {
                holder: entity.uuid.to_string(),
                called: entity.kind.clone(),
            },
        })
    }

    /// A holder who is called what the scoreboard knows them by.
    #[must_use]
    pub fn named(name: &str) -> Self {
        Self {
            holder: name.into(),
            called: name.into(),
        }
    }
}

/// One of `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `<`, `>` and `><`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    /// `=`.
    Assign,
    /// `+=`.
    Add,
    /// `-=`.
    Subtract,
    /// `*=`.
    Multiply,
    /// `/=`, rounded down.
    Divide,
    /// `%=`, with the sign of the divisor.
    Remainder,
    /// `<`.
    Least,
    /// `>`.
    Most,
    /// `><`.
    Swap,
}

impl Operation {
    /// The operation that vanilla writes `symbol`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn parse(symbol: &str) -> Result<Self, Error> {
        Ok(match symbol {
            "=" => Self::Assign,
            "+=" => Self::Add,
            "-=" => Self::Subtract,
            "*=" => Self::Multiply,
            "/=" => Self::Divide,
            "%=" => Self::Remainder,
            "<" => Self::Least,
            ">" => Self::Most,
            "><" => Self::Swap,
            _ => return Err(Error::new("Invalid operation")),
        })
    }

    /// What the target's score is after it, from both scores before it.
    pub(super) fn apply(self, target: i32, source: i32) -> Result<i32, Error> {
        let zero = || Error::new("Cannot divide by zero");
        Ok(match self {
            Self::Assign | Self::Swap => source,
            Self::Add => target.wrapping_add(source),
            Self::Subtract => target.wrapping_sub(source),
            Self::Multiply => target.wrapping_mul(source),
            Self::Divide => {
                if source == 0 {
                    return Err(zero());
                }
                let quotient = target.wrapping_div(source);
                let inexact = target.wrapping_rem(source) != 0;
                quotient - i32::from(inexact && (target < 0) != (source < 0))
            }
            Self::Remainder => {
                if source == 0 {
                    return Err(zero());
                }
                let rest = target.wrapping_rem(source);
                if rest != 0 && (rest < 0) != (source < 0) {
                    rest + source
                } else {
                    rest
                }
            }
            Self::Least => target.min(source),
            Self::Most => target.max(source),
        })
    }
}

/// What a `players` command does with the scores of those it means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScoreOp {
    /// `list <target>`.
    List,
    /// `get <target> <objective>`.
    Get(String),
    /// `set <targets> <objective> <score>`.
    Set(String, i32),
    /// `add <targets> <objective> <score>`.
    Add(String, i32),
    /// `remove <targets> <objective> <score>`.
    Remove(String, i32),
    /// `reset <targets> [objective]`.
    Reset(Option<String>),
    /// `enable <targets> <objective>`.
    Enable(String),
    /// `operation <targets> <objective> <operation> <source> <objective>`.
    Operation(String, Operation, String),
}

impl ScoreOp {
    /// Whether the command asks and changes nothing, so no other operator hears of it.
    #[must_use]
    pub fn asks(&self) -> bool {
        matches!(self, Self::List | Self::Get(_))
    }
}

#[cfg(test)]
mod tests {
    use super::Operation;

    #[test]
    fn division_and_remainder_round_down_as_vanilla_does() {
        assert_eq!(Operation::Divide.apply(-7, 2).ok(), Some(-4));
        assert_eq!(Operation::Remainder.apply(-7, 2).ok(), Some(1));
        assert_eq!(Operation::Remainder.apply(7, -2).ok(), Some(-1));
        assert!(Operation::Divide.apply(1, 0).is_err());
    }
}
