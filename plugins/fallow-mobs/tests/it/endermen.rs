//! What a player sees of the endermen of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// Where the enderman stands at first.
const START: [f64; 3] = [8.5, 64.0, 0.5];
/// A look from `alice` at its eyes, and one the other way.
const AT_ITS_EYES: &str = "tp alice 0.5 64 0.5 -90 -6.6";
const AWAY: &str = "tp alice 0.5 64 0.5 90 0";

/// An enderman eight blocks east of `alice`, who is in survival at midnight.
fn arena() -> Scenario {
    watched()
        .console(1, "gamemode survival alice")
        .console(1, "difficulty hard")
        .console(1, "time set midnight")
        .console(1, "gamerule spawn_mobs false")
}

fn summoned(scenario: Scenario) -> Scenario {
    scenario.console(2, "summon minecraft:enderman 8.5 64 0.5")
}

fn slain(view: &View) -> bool {
    let said = view.messages("alice");
    said.iter()
        .any(|l| l.contains("death.attack.mob(alice,Enderman)"))
}

/// Whether it was seen farther than `far` from where it began.
fn left(view: &View, far: f64) -> bool {
    view.entities("alice").iter().any(|s| {
        let [x, _, z] = s.at;
        s.kind == "enderman" && (x - START[0]).hypot(z - START[2]) > far
    })
}

/// Whether it ever moved more than 4 blocks from one step to the next, as only a teleport does.
fn jumped(view: &View) -> bool {
    let seen = view.entities("alice");
    let own: Vec<_> = seen.iter().filter(|s| s.kind == "enderman").collect();
    own.windows(2).any(|pair| {
        let [a, b] = [pair[0].at, pair[1].at];
        (a[0] - b[0]).hypot(a[2] - b[2]) > 4.0
    })
}

#[test]
fn a_look_at_its_eyes_holds_it_and_it_kills_who_looks_away() {
    summoned(arena())
        .console(3, AT_ITS_EYES)
        .steps(100)
        .assert(|view| {
            assert!(!slain(view), "{:?}", view.messages("alice"));
            assert!(!left(view, 1.0), "{:?}", view.entities("alice"));
        });
    summoned(arena())
        .console(3, AT_ITS_EYES)
        .console(40, AWAY)
        .steps(600)
        .assert(|view| {
            assert!(slain(view), "{:?}", view.entities("alice"));
        });
}

#[test]
fn it_attacks_nobody_who_does_not_look_or_who_wears_a_pumpkin() {
    summoned(arena())
        .console(3, AWAY)
        .steps(300)
        .assert(|view| assert!(!slain(view), "{:?}", view.messages("alice")));
    let commands = arena().sibling("fallow-commands");
    summoned(commands)
        .console(
            1,
            "item replace entity alice armor.head with minecraft:carved_pumpkin",
        )
        .console(3, AT_ITS_EYES)
        .console(40, AWAY)
        .steps(400)
        .assert(|view| assert!(!slain(view), "{:?}", view.messages("alice")));
}

#[test]
fn it_teleports_away_from_water() {
    let wet = arena()
        .console(1, "fill 7 64 -1 9 64 1 minecraft:water")
        .console(3, AWAY);
    summoned(wet).steps(100).assert(|view| {
        assert!(jumped(view), "{:?}", view.entities("alice"));
    });
}

#[test]
fn it_teleports_away_from_an_arrow() {
    let dispenser = "setblock 2 64 0 minecraft:dispenser[facing=east]\
                     {Items:[{Slot:0b,id:\"minecraft:arrow\",count:1}]}";
    summoned(arena())
        .console(3, AWAY)
        .console(5, dispenser)
        .console(20, "setblock 1 64 0 minecraft:redstone_block")
        .steps(60)
        .assert(|view| {
            assert!(jumped(view), "{:?}", view.entities("alice"));
        });
}

/// A cell of sand around the enderman, and how much of it is gone after `steps`.
fn sand(griefing: bool, steps: u64, check: impl FnOnce(usize)) {
    let mut scenario = arena()
        .console(1, &format!("gamerule mob_griefing {griefing}"))
        .console(1, "fill 7 64 -1 9 66 1 minecraft:sand")
        .console(1, "fill 8 64 0 8 66 0 minecraft:air")
        .console(3, AWAY);
    for x in 7..=9 {
        for z in -1..=1 {
            for y in (64..=66).filter(|_| (x, z) != (8, 0)) {
                scenario = scenario.observe_block(steps, "alice", x, y, z);
            }
        }
    }
    summoned(scenario).steps(steps).assert(|view| {
        let seen = view.blocks("alice");
        assert_eq!(seen.len(), 24, "{seen:?}");
        check(seen.iter().filter(|b| b.ends_with("air")).count());
    });
}

#[test]
fn it_takes_up_blocks_only_while_mobs_may_grief() {
    sand(true, 600, |gone| assert!(gone >= 1, "it took nothing"));
    sand(false, 600, |gone| assert_eq!(gone, 0));
}
