//! Where the stacks of a roll go, as vanilla puts them.

use alloc::vec::Vec;

use orewyn::loot::LootStack;
use orewyn::random::Random;

/// Spreads `stacks` over the `free` slots and returns each stack with its slot.
/// Larger stacks are split while slots remain, and stacks beyond the last free
/// slot are dropped, as vanilla drops them.
#[must_use]
pub fn place(
    stacks: Vec<LootStack>,
    mut free: Vec<u8>,
    random: &mut Random,
) -> Vec<(u8, LootStack)> {
    shuffle(&mut free, random);
    let stacks = split(stacks, free.len(), random);
    free.into_iter().rev().zip(stacks).collect()
}

fn index(random: &mut Random, bound: usize) -> usize {
    // Both casts keep the value: it is below `bound`, which is a `usize`.
    usize::try_from(random.below(bound as u64)).unwrap_or(0)
}

/// Shuffles the list in place.
fn shuffle<T>(items: &mut [T], random: &mut Random) {
    for end in (2..=items.len()).rev() {
        items.swap(end - 1, index(random, end));
    }
}

/// Splits stacks at random and shuffles them, to fill the free slots.
fn split(stacks: Vec<LootStack>, slots: usize, random: &mut Random) -> Vec<LootStack> {
    let (mut large, mut done): (Vec<_>, Vec<_>) = stacks
        .into_iter()
        .filter(|s| s.count > 0)
        .partition(|s| s.count > 1);
    while slots > done.len() + large.len() && !large.is_empty() {
        let mut stack = large.remove(index(random, large.len()));
        let half = u64::from(stack.count / 2);
        let amount = u32::try_from(random.below(half) + 1).unwrap_or(1);
        stack.count -= amount;
        let mut other = stack.clone();
        other.count = amount;
        for part in [stack, other] {
            if part.count > 1 && random.below(2) == 0 {
                large.push(part);
            } else {
                done.push(part);
            }
        }
    }
    done.append(&mut large);
    shuffle(&mut done, random);
    done
}
