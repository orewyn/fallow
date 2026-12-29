//! `/swing`, with vanilla's messages.

use orewyn::cmd::Entity;
use orewyn::prelude::*;

use crate::living::bare;
use crate::teleport::called;

/// The swing that `/swing` plays when it names no animation: that of a hit.
pub const SWING_ANIMATION: SwingAnimation = SwingAnimation::Whack;

/// The ticks of a swing that names no duration.
pub const SWING_TICKS: u32 = 6;

/// `/swing`: swings the arm of every target that is alive. Answers how many swung, and
/// what to say. Needs `host:entities/any`.
///
/// # Errors
///
/// When no target is alive, with vanilla's message, or `ticks` is 0.
pub fn swing(
    ctx: &mut Ctx,
    targets: &[Entity],
    hand: Hand,
    animation: SwingAnimation,
    ticks: u32,
) -> Result<(usize, Text), Error> {
    let living: Vec<&Entity> = targets.iter().filter(|t| !bare(&t.kind)).collect();
    for target in &living {
        ctx.play_swing_any(target.uuid, hand, animation, ticks)?;
    }
    let said = match living.as_slice() {
        [] => {
            return Err(Error::from(String::from(
                "No living entities were found to swing",
            )));
        }
        [one] => {
            let name = called(ctx, one)?;
            text!("Made {name} swing an arm")
        }
        many => {
            let count = many.len();
            text!("Made {count} entities swing their arms")
        }
    };
    Ok((living.len(), said))
}
