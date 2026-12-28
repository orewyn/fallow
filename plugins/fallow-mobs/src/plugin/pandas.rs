//! What the pandas of `fallow:mobs` need of the instance beyond their minds: the genes in
//! their saved data, which their minds hear of as their variant, the bamboo that two in love
//! need near to breed, the slime ball of a sneeze and the food that is eaten up.

use alloc::collections::{BTreeMap, BTreeSet};

use fallow_mobs::{Births, Genes};
use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobLooks, MobSense};
use orewyn::chunks::ticks::TickRandom;
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;
use orewyn::world::host::types::handles::WorldHandle as Handle;

use super::shared::{People, people, target};

/// The most pandas and drops that are kept.
const MOST: usize = 1024;
/// The type that this looks after.
const PANDA: &str = "panda";
/// The keys of vanilla for the genes.
const GENES: [&str; 2] = ["MainGene", "HiddenGene"];
/// How far to the sides and up vanilla looks for bamboo.
const SIDE: i32 = 7;
const UP: i32 = 2;
/// Ticks between two looks for bamboo.
const LOOK_EVERY: u64 = 20;
/// One sneeze in this many drops a slime ball.
const SLIME_ONE_IN: u32 = 700;

/// A panda in love, and whether bamboo is near.
struct Lover {
    world: Handle,
    feet: [f64; 3],
    fed: bool,
}

/// What the plugin does for the pandas.
#[derive(Default)]
pub(crate) struct Pandas {
    genes: BTreeMap<u128, Genes>,
    unknown: Vec<u128>,
    /// What was asked of the data of a panda, and which gene.
    asked: Vec<(Ticket, u128, usize)>,
    /// The genes that have answered, of those that are not both there.
    told: BTreeMap<u128, [Option<String>; 2]>,
    /// The genes to write into the data of pandas.
    write: Vec<(u128, Genes)>,
    births: Births,
    lovers: BTreeMap<u128, Lover>,
    sneezed: Vec<(Handle, [f64; 3])>,
    ate: Vec<u128>,
    ticks: u64,
}

fn is_panda(mob: &MobSense) -> bool {
    mob.kind == PANDA
}

impl Pandas {
    /// Before the minds choose: each panda hears its personality, and only one with bamboo
    /// near is in love.
    pub(crate) fn before(&mut self, world: Handle, batch: &mut MobBatch) {
        let mut unfed = BTreeSet::new();
        for mob in batch.mobs.iter_mut().filter(|m| is_panda(m)) {
            match self.genes.get(&mob.id) {
                Some(genes) => mob.variant = Some(genes.personality().into()),
                None if self.unknown.len() < MOST => self.unknown.push(mob.id),
                None => {}
            }
            if !mob.in_love {
                self.lovers.remove(&mob.id);
            } else if self.lovers.len() < MOST {
                let lover = self.lovers.entry(mob.id).or_insert(Lover {
                    world,
                    feet: mob.feet,
                    fed: false,
                });
                lover.feet = mob.feet;
                mob.in_love = lover.fed;
                if !lover.fed {
                    unfed.insert(mob.id);
                }
            }
        }
        for (kind, peers) in &mut batch.peers {
            if kind == PANDA {
                for peer in peers.iter_mut().filter(|p| unfed.contains(&p.id)) {
                    peer.in_love = false;
                }
            }
        }
    }

    /// After the minds chose: babies take their parents' genes, sneezes may drop a slime
    /// ball and food that was eaten goes.
    pub(crate) fn after(&mut self, world: Handle, batch: &MobBatch, chosen: &[MobAnswer]) {
        for (baby, [a, b]) in self.births.born(batch, chosen, is_panda) {
            let (Some(&a), Some(&b)) = (self.genes.get(&a), self.genes.get(&b)) else {
                continue;
            };
            let mut random = TickRandom::new(&[u64::try_from(baby >> 64).unwrap_or(0), self.ticks]);
            let genes = Genes::of_child(a, b, &mut random);
            self.know(baby, genes);
            self.write.push((baby, genes));
        }
        let sneeze_ends = MobLooks::default().flag("sneezing", false);
        let meal_ends = MobLooks::default()
            .flag("sitting", false)
            .flag("eating", false);
        for answer in chosen {
            let Some(mob) = batch.mobs.iter().find(|m| m.number == answer.number) else {
                continue;
            };
            if !is_panda(mob) {
                continue;
            }
            if answer.action.looks == sneeze_ends && self.sneezed.len() < MOST {
                self.sneezed.push((world, mob.feet));
            }
            // One that stops before the end drops its food instead.
            if answer.action.looks == meal_ends
                && answer.action.throw_item.is_none()
                && self.ate.len() < MOST
            {
                self.ate.push(mob.id);
            }
        }
    }

    fn know(&mut self, mob: u128, genes: Genes) {
        self.unknown.retain(|&m| m != mob);
        if self.genes.len() >= MOST {
            self.genes.pop_first();
        }
        self.genes.insert(mob, genes);
    }

    pub(crate) fn read(&mut self, reply: &Answer<Vec<Tag>>) {
        let Some(at) = self.asked.iter().position(|a| a.0 == reply.ticket) else {
            return;
        };
        let (_, mob, which) = self.asked.remove(at);
        let name = match reply.result.as_ref().ok().and_then(|data| data.first()) {
            Some(Tag::String(name)) => name.clone(),
            _ => String::new(),
        };
        self.told.entry(mob).or_default()[which] = Some(name);
        let Some([Some(main), Some(hidden)]) = self.told.get(&mob) else {
            return;
        };
        let genes = Genes::named(main, hidden);
        self.told.remove(&mob);
        if self.genes.contains_key(&mob) {
            return;
        }
        let genes = genes.unwrap_or_else(|| {
            let seed = u64::try_from(mob >> 64).unwrap_or(0);
            let genes = Genes::drawn(&mut TickRandom::new(&[seed, self.ticks]));
            self.write.push((mob, genes));
            genes
        });
        self.know(mob, genes);
    }

    /// What waits for a tick: the genes to write and read, the bamboo to look for, the
    /// slime balls and the food.
    pub(crate) fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        self.ticks += 1;
        for (mob, genes) in core::mem::take(&mut self.write) {
            let saved = [(GENES[0], genes.main), (GENES[1], genes.hidden)]
                .map(|(key, gene)| (key.into(), Tag::String(gene.into())));
            ctx.merge_data_tag(
                DataTarget::Entity(&target(mob)),
                "",
                Tag::Compound(saved.into()),
            )?;
        }
        for mob in core::mem::take(&mut self.unknown) {
            if self.asked.iter().any(|a| a.1 == mob) {
                continue;
            }
            for (which, key) in GENES.into_iter().enumerate() {
                let ticket = ctx.fetch_data(DataTarget::Entity(&target(mob)), key)?;
                self.asked.push((ticket, mob, which));
            }
        }
        for mob in core::mem::take(&mut self.ate) {
            ctx.remove_data(DataTarget::Entity(&target(mob)), "equipment.mainhand")?;
        }
        self.look_for_bamboo(ctx)?;
        self.sneeze(ctx)
    }

    fn look_for_bamboo(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        if self.lovers.is_empty() || !self.ticks.is_multiple_of(LOOK_EVERY) {
            return Ok(());
        }
        let people = people(ctx);
        let worlds = People::worlds(ctx, &people)?;
        for lover in self.lovers.values_mut() {
            let Some(world) = worlds.of(lover.world) else {
                continue;
            };
            let [x, y, z] = orewyn::mobs::block_of(lover.feet);
            let near: Vec<[i32; 3]> = (0..=UP)
                .flat_map(|dy| (-SIDE..=SIDE).map(move |dx| (dx, dy)))
                .flat_map(|(dx, dy)| (-SIDE..=SIDE).map(move |dz| [x + dx, y + dy, z + dz]))
                .collect();
            let blocks = ctx.blocks(world, &near)?;
            // Each kind of block once, as bamboo has many states.
            let kinds: BTreeSet<BlockState> = blocks.into_iter().flatten().collect();
            lover.fed = false;
            for kind in kinds {
                let name = ctx.block_state_name(kind)?;
                let name = name.trim_start_matches("minecraft:");
                lover.fed |= name == "bamboo" || name.starts_with("bamboo[");
            }
        }
        Ok(())
    }

    fn sneeze(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        let sneezed = core::mem::take(&mut self.sneezed);
        if sneezed.is_empty() {
            return Ok(());
        }
        let people = people(ctx);
        let worlds = People::worlds(ctx, &people)?;
        let mut random = TickRandom::new(&[self.ticks]);
        for (handle, feet) in sneezed {
            if random.next_below(SLIME_ONE_IN) == 0
                && let Some(world) = worlds.of(handle)
            {
                ctx.spawn_item(world, feet, [0.0; 3], &Item::new("slime_ball"), 0)?;
            }
        }
        Ok(())
    }
}
