//! The two genes of a mob that has a personality, as vanilla's `Panda.Gene`: how a new one
//! draws them, how a baby takes them from its parents and what they make it.

use orewyn::chunks::ticks::TickRandom;

/// The genes that hide unless a mob has two of them.
const RECESSIVE: [&str; 2] = ["brown", "weak"];
/// One gene in this many of a baby is drawn anew.
const MUTATES: u32 = 32;

/// The main and the hidden gene of a mob, by vanilla's names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Genes {
    /// The gene that shows.
    pub main: &'static str,
    /// The gene that it only passes on.
    pub hidden: &'static str,
}

const NAMES: [&str; 7] = [
    "normal",
    "lazy",
    "worried",
    "playful",
    "brown",
    "weak",
    "aggressive",
];

/// A gene that nothing is known of.
fn draw(random: &mut TickRandom) -> &'static str {
    match random.next_below(16) {
        0 => "lazy",
        1 => "worried",
        2 => "playful",
        4 => "aggressive",
        3 | 5..=8 => "weak",
        9 | 10 => "brown",
        _ => "normal",
    }
}

/// The name among vanilla's that `name` is.
fn known(name: &str) -> Option<&'static str> {
    NAMES.into_iter().find(|n| *n == name)
}

impl Genes {
    /// The genes of a new mob without parents.
    #[must_use]
    pub fn drawn(random: &mut TickRandom) -> Self {
        Self {
            main: draw(random),
            hidden: draw(random),
        }
    }

    /// The genes that vanilla's names stand for; `None` when one is no gene.
    #[must_use]
    pub fn named(main: &str, hidden: &str) -> Option<Self> {
        Some(Self {
            main: known(main)?,
            hidden: known(hidden)?,
        })
    }

    /// The genes of the baby of `a` and `b`: one of each, in either place, and rarely a
    /// new one.
    #[must_use]
    pub fn of_child(a: Self, b: Self, random: &mut TickRandom) -> Self {
        let (first, second) = if random.next_below(2) == 0 {
            (a, b)
        } else {
            (b, a)
        };
        let mut pick = |of: Self| {
            if random.next_below(2) == 0 {
                of.main
            } else {
                of.hidden
            }
        };
        let (mut main, mut hidden) = (pick(first), pick(second));
        if random.next_below(MUTATES) == 0 {
            main = draw(random);
        }
        if random.next_below(MUTATES) == 0 {
            hidden = draw(random);
        }
        Self { main, hidden }
    }

    /// The gene that the mob acts and looks by.
    #[must_use]
    pub fn personality(self) -> &'static str {
        if RECESSIVE.contains(&self.main) && self.main != self.hidden {
            "normal"
        } else {
            self.main
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weak_gene_hides_behind_one_of_another_kind() {
        let carrier = Genes::named("weak", "lazy").expect("genes");
        assert_eq!(carrier.personality(), "normal");
        let weak = Genes::named("weak", "weak").expect("genes");
        assert_eq!(weak.personality(), "weak");
        assert!(Genes::named("sleepy", "lazy").is_none());
    }

    #[test]
    fn a_baby_takes_a_gene_from_each_parent_and_rarely_a_new_one() {
        let lazy = Genes::named("lazy", "lazy").expect("genes");
        let playful = Genes::named("playful", "playful").expect("genes");
        let mut random = TickRandom::new(&[1]);
        let both = (0..100)
            .map(|_| Genes::of_child(lazy, playful, &mut random))
            .filter(|c| {
                [c.main, c.hidden].contains(&"lazy") && [c.main, c.hidden].contains(&"playful")
            })
            .count();
        assert!(both > 80, "{both}");
    }
}
