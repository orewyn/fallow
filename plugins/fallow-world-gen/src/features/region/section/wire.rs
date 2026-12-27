//! A [`Section`] as bytes: what [`Writer::runs`] writes for its states, made from the packed
//! form and read back into it, without a search for the place of each block.

use super::{SECTION, Section, State};
use crate::wire::{Reader, Writer};

/// Writes the section whose blocks have the places `indices` in `palette`, which holds each
/// state once, in the order in which the blocks first have them.
fn write_placed(to: &mut Writer, palette: impl Fn(usize) -> State, indices: &[u8; SECTION]) {
    let last = indices.iter().copied().max().unwrap_or_default();
    to.var(u32::from(last) + 1);
    for place in 0..=usize::from(last) {
        to.var(palette(place));
    }
    // One state alone needs no runs.
    if last > 0 {
        to.run_places(indices, u32::from);
    }
}

impl Section {
    pub(in crate::features::region) fn write(&self, to: &mut Writer) {
        let mut indices = [0; SECTION];
        // A place of 2 or 4 bits fits a byte.
        let narrow = |place: usize| place.to_le_bytes()[0];
        match self {
            Self::Two(kept) => {
                kept.map_into::<u8, 4>(&mut indices, narrow);
                write_placed(to, |at| State::from(kept.palette[at]), &indices);
            }
            Self::Four(kept) => {
                kept.map_into::<u8, 2>(&mut indices, narrow);
                write_placed(to, |at| State::from(kept.palette[at]), &indices);
            }
            Self::Eight(kept) => write_placed(to, |at| kept.palette[at], &kept.indices),
            Self::Uniform(state) => {
                to.var(1);
                to.var(*state);
            }
            Self::Narrow(_) | Self::Wide(_) => {
                let mut states = [0; SECTION];
                self.unpack_into(&mut states);
                to.runs(&states);
            }
        }
    }

    pub(in crate::features::region) fn read(from: &mut Reader<'_>) -> Option<Self> {
        let mut ahead = Reader(from.0);
        let states = ahead.palette()?;
        if let [only] = states[..] {
            *from = ahead;
            return Some(Self::Uniform(only));
        }
        let mut palette = [0; 256];
        let Some(used) = palette.get_mut(..states.len()) else {
            // Too many states for places of a byte.
            let mut blocks = [0; SECTION];
            from.runs(&mut blocks)?;
            return Some(Self::pack(&blocks));
        };
        used.copy_from_slice(&states);
        let mut indices = [0; SECTION];
        ahead.run_places(&mut indices, |at| {
            (at < states.len()).then(|| at.to_le_bytes()[0])
        })?;
        *from = ahead;
        Some(Self::placed(&palette, states.len(), &indices))
    }
}

#[cfg(test)]
mod tests {
    use super::{Reader, SECTION, Section, State, Writer};

    #[test]
    fn a_section_is_written_as_the_runs_of_its_states_and_read_back() {
        for count in [1, 2, 4, 5, 16, 17, 256, 257] {
            for base in [0, 70_000] {
                // Runs, and every state at least once, the first ones not the smallest.
                let states: [State; SECTION] = core::array::from_fn(|i| {
                    base + State::try_from(count - 1 - (i / 3) % count).unwrap()
                });
                let mut expected = Writer::default();
                expected.runs(&states);
                let mut written = Writer::default();
                Section::pack(&states).write(&mut written);
                assert_eq!(written.0, expected.0, "{count} states from {base}");
                let mut rest = Reader(&written.0);
                let mut unpacked = [State::MAX; SECTION];
                Section::read(&mut rest).unwrap().unpack_into(&mut unpacked);
                assert_eq!(unpacked, states, "{count} states from {base}");
                assert!(rest.0.is_empty());
                let cut = &written.0[..written.0.len() - 1];
                assert!(Section::read(&mut Reader(cut)).is_none());
            }
        }
    }
}
