//! The packed form of one chunk section: most hold one state or few.

use alloc::boxed::Box;

use crate::features::registry::State;

mod wire;

/// The blocks of a chunk section.
pub(super) const SECTION: usize = 4096;

/// Few states that fit 16 bits, and for each block a place in them of 2 or 4 bits, in bytes
/// that hold the first block in their low bits.
pub(super) struct Few<const BYTES: usize> {
    palette: [u16; 16],
    indices: [u8; BYTES],
}

impl<const BYTES: usize> Few<BYTES> {
    /// The blocks of one byte, and the bits of each.
    const BLOCKS: usize = SECTION / BYTES;
    const BITS: usize = 8 / Self::BLOCKS;
    /// The bits of one place, which the palette of 16 always holds.
    const MASK: usize = (1 << Self::BITS) - 1;

    /// `None` when the states are too many or too large for it.
    fn new(found: &[State], indices: &[u8; SECTION]) -> Option<Box<Self>> {
        let fits =
            found.len() <= 1 << Self::BITS && found.iter().all(|s| u16::try_from(*s).is_ok());
        fits.then(|| {
            let mut kept = Box::new(Self {
                palette: [0; 16],
                indices: [0; BYTES],
            });
            for (held, state) in kept.palette.iter_mut().zip(found) {
                *held = u16::try_from(*state).unwrap_or_default();
            }
            for (byte, blocks) in kept.indices.iter_mut().zip(indices.chunks(Self::BLOCKS)) {
                *byte = (blocks.iter().rev()).fold(0, |byte, at| (byte << Self::BITS) | at);
            }
            kept
        })
    }

    /// `N` is [`Self::BLOCKS`], which a type cannot name here.
    fn unpack_into<const N: usize>(&self, states: &mut [State; SECTION]) {
        let palette = self.palette.map(State::from);
        self.map_into::<State, N>(states, |place| palette[place]);
    }

    /// Writes over `blocks` what `of` makes of the place of each block.
    fn map_into<T, const N: usize>(&self, blocks: &mut [T; SECTION], of: impl Fn(usize) -> T) {
        let blocks = blocks.as_chunks_mut::<N>().0;
        for (byte, blocks) in self.indices.iter().zip(blocks) {
            let byte = usize::from(*byte);
            *blocks = core::array::from_fn(|at| of((byte >> (at * Self::BITS)) & (Self::MASK)));
        }
    }
}

/// At most 256 states, and a byte a block.
pub(super) struct Bytes {
    palette: [State; 256],
    indices: [u8; SECTION],
}

pub(super) enum Section {
    /// Every block is this state.
    Uniform(State),
    /// At most 4 states, at 2 bits a block. Boxed as one, as the next two, to keep a
    /// `Section` small.
    Two(Box<Few<1024>>),
    /// At most 16 states, at 4 bits a block.
    Four(Box<Few<2048>>),
    /// At most 256 states.
    Eight(Box<Bytes>),
    /// More states, when all of them fit 16 bits.
    Narrow(Box<[u16]>),
    Wide(Box<[State]>),
}

/// The states of a section in the order in which they first appear, and for each block the
/// place of its state; `None` above 256 states.
fn palette(states: &[State; SECTION]) -> Option<([State; 256], usize, [u8; SECTION])> {
    let mut palette = [0; 256];
    let mut len = 0;
    let mut indices = [0; SECTION];
    // Terrain sets long runs: try the last state first.
    let mut last = None;
    for (state, index) in states.iter().zip(&mut indices) {
        *index = match last {
            Some((held, at)) if held == *state => at,
            _ => {
                let found = palette[..len].iter().position(|held| held == state);
                let at = found.unwrap_or(len);
                if at == len {
                    *palette.get_mut(len)? = *state;
                    len += 1;
                }
                let at = u8::try_from(at).ok()?;
                last = Some((*state, at));
                at
            }
        };
    }
    Some((palette, len, indices))
}

impl Section {
    /// Packs a section, in one pass and with no allocation but what is kept.
    pub(super) fn pack(states: &[State; SECTION]) -> Self {
        // Most sections: air or stone alone, found without a branch for each block.
        let first = states[0];
        if states.iter().fold(0, |differ, s| differ | (s ^ first)) == 0 {
            return Self::Uniform(first);
        }
        match palette(states) {
            Some((found, len, indices)) => Self::placed(&found, len, &indices),
            // Checked first, so that the copy is allocated once, at its size.
            None if states.iter().all(|s| u16::try_from(*s).is_ok()) => Self::Narrow(
                states
                    .iter()
                    .map(|s| u16::try_from(*s).unwrap_or_default())
                    .collect(),
            ),
            None => Self::Wide(states.as_slice().into()),
        }
    }

    /// The section of the first `len` states of `found`, and for each block the place of its
    /// state among them.
    fn placed(found: &[State; 256], len: usize, indices: &[u8; SECTION]) -> Self {
        let used = &found[..len];
        Few::new(used, indices)
            .map(Self::Two)
            .or_else(|| Few::new(used, indices).map(Self::Four))
            .unwrap_or_else(|| {
                Self::Eight(Box::new(Bytes {
                    palette: *found,
                    indices: *indices,
                }))
            })
    }

    /// Writes the states of the section over `states`.
    pub(super) fn unpack_into(&self, states: &mut [State; SECTION]) {
        match self {
            Self::Uniform(state) => states.fill(*state),
            Self::Two(kept) => kept.unpack_into::<4>(states),
            Self::Four(kept) => kept.unpack_into::<2>(states),
            Self::Eight(kept) => {
                for (state, at) in states.iter_mut().zip(&kept.indices) {
                    *state = kept.palette[usize::from(*at)];
                }
            }
            Self::Narrow(narrow) => {
                for (state, held) in states.iter_mut().zip(narrow) {
                    *state = State::from(*held);
                }
            }
            Self::Wide(wide) => states.copy_from_slice(wide),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SECTION, Section, State};

    #[test]
    fn a_section_of_any_number_of_states_unpacks_to_what_was_packed() {
        for count in [1, 2, 4, 5, 16, 17, 256, 257] {
            for base in [0, 70_000] {
                // Runs, and every state at least once.
                let states: [State; SECTION] =
                    core::array::from_fn(|i| base + State::try_from((i / 3) % count).unwrap());
                let mut unpacked = [State::MAX; SECTION];
                Section::pack(&states).unpack_into(&mut unpacked);
                assert_eq!(unpacked, states, "{count} states from {base}");
            }
        }
    }
}
