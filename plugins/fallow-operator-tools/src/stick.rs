//! What a click with the debug stick chooses, apart from any world.

use alloc::string::String;

/// The property that a click settles on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen {
    /// The name of the property.
    pub property: String,
    /// Its value on the clicked block.
    pub value: String,
}

/// The property that a left click selects after `selected`, of the `pairs` of a block in their
/// order. Without a choice, forwards starts at the first property and backwards at the last.
/// `None` for a block without properties.
#[must_use]
pub fn next_property(
    pairs: &[(&str, &str)],
    selected: Option<&str>,
    backwards: bool,
) -> Option<Chosen> {
    let len = pairs.len();
    let at = selected.and_then(|name| pairs.iter().position(|p| p.0 == name));
    let next = match (at, backwards) {
        (Some(at), false) => at + 1,
        (Some(at), true) => at + len.saturating_sub(1),
        (None, false) => 0,
        (None, true) => len.saturating_sub(1),
    };
    let (property, value) = *pairs.get(next.checked_rem(len)?)?;
    Some(Chosen {
        property: property.into(),
        value: value.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAIRS: [(&str, &str); 3] = [("facing", "north"), ("half", "bottom"), ("shape", "left")];

    fn chosen(selected: Option<&str>, backwards: bool) -> Option<String> {
        next_property(&PAIRS, selected, backwards).map(|c| c.property)
    }

    #[test]
    fn a_left_click_goes_round_the_properties_in_both_ways() {
        assert_eq!(chosen(None, false).as_deref(), Some("facing"));
        assert_eq!(chosen(None, true).as_deref(), Some("shape"));
        assert_eq!(chosen(Some("shape"), false).as_deref(), Some("facing"));
        assert_eq!(chosen(Some("facing"), true).as_deref(), Some("shape"));
        assert_eq!(next_property(&[], None, false), None);
    }
}
