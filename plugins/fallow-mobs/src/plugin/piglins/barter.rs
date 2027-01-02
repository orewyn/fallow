//! The barter of a piglin: an ingot, a while of admiring it and something for it.

use fallow_mobs::GOLD_INGOT;
use orewyn::Uuid;
use orewyn::chunks::mobs::{ClickAnswer, MobAnswer, MobBatch, MobSense, MobTarget};
use orewyn::prelude::*;

use super::{State, near};

/// The loot table of what a piglin gives for an ingot.
const BARTER: &str = "minecraft:gameplay/piglin_bartering";
/// The ticks for which a piglin admires an ingot.
const ADMIRES: u32 = 120;
/// How near an ingot on the ground has to be to be picked up.
const REACH: f64 = 1.5;

/// Makes `answer` leave everyone alone.
pub(super) fn calm(answer: &mut MobAnswer) {
    answer.action.target = MobTarget::Nobody;
    answer.action.attack = None;
}

/// One tick of the barter of a piglin: it takes an ingot, admires it for a while and gives
/// something for it.
pub(super) fn barter(
    ctx: &mut Ctx,
    world: WorldHandle,
    batch: &MobBatch,
    mob: &MobSense,
    state: &mut State,
    answer: &mut MobAnswer,
    turns: bool,
) -> Result<(), Error> {
    let id = Uuid(mob.id);
    if state.admiring == 0 {
        if mob.baby || turns || mob.hurt || mob.target.is_some() {
            return Ok(());
        }
        if mob.clicked.as_ref().is_some_and(|c| c.item == GOLD_INGOT) {
            answer.action.answer = Some(ClickAnswer::Use);
        } else if !pick_up(ctx, mob)? {
            return Ok(());
        }
        state.admiring = ADMIRES;
        return ctx.equip_any(id, &[(EquipmentSlot::OffHand, Some(Item::new(GOLD_INGOT)))]);
    }
    calm(answer);
    (answer.action.drive.ahead, answer.action.drive.side) = (0.0, 0.0);
    state.admiring -= 1;
    let stopped = mob.hurt || turns;
    if stopped {
        state.admiring = 0;
    }
    if state.admiring > 0 {
        return Ok(());
    }
    ctx.equip_any(id, &[(EquipmentSlot::OffHand, None)])?;
    let from = Vec3::new(
        mob.feet.x,
        mob.feet.y + f64::from(mob.size[2]) - 0.3,
        mob.feet.z,
    );
    // One that is stopped drops the ingot, and gives nothing for it.
    if stopped {
        return ctx.spawn_item(world, from, [0.0, 0.2, 0.0], &Item::new(GOLD_INGOT), 40);
    }
    let velocity = towards(batch, from);
    for item in ctx.roll_loot_with(world, BARTER, &LootContext::default())? {
        ctx.spawn_item(world, from, velocity, &item, 10)?;
    }
    Ok(())
}

/// The velocity of a throw from `from` towards the nearest player.
fn towards(batch: &MobBatch, from: Vec3) -> [f64; 3] {
    let far = |at: Vec3| {
        let [x, z] = [at.x - from.x, at.z - from.z];
        x * x + z * z
    };
    let players = batch.players.iter().map(|p| p.feet);
    let nearest = players.min_by(|&a, &b| far(a).total_cmp(&far(b)));
    nearest.map_or([0.0, 0.2, 0.0], |at| {
        let long = (at.x - from.x).abs().max((at.z - from.z).abs()).max(0.1);
        [
            0.3 * (at.x - from.x) / long,
            0.2,
            0.3 * (at.z - from.z) / long,
        ]
    })
}

/// Takes one ingot of a stack on the ground that the piglin reaches.
fn pick_up(ctx: &mut Ctx, mob: &MobSense) -> Result<bool, Error> {
    let found = mob
        .items
        .iter()
        .find(|i| i.item == GOLD_INGOT && near(mob.feet, i.feet, REACH));
    let Some(item) = found else {
        return Ok(false);
    };
    if item.count > 1 {
        let rest = Item::new(GOLD_INGOT).count(item.count - 1);
        ctx.set_item_slot(Uuid(item.id), "contents", Some(&rest))?;
    } else {
        ctx.kill_any(Uuid(item.id))?;
    }
    Ok(true)
}
