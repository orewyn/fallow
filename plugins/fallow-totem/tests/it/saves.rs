//! The rules run in an instance: a totem saves a player and a mob from a blow that would kill.

use orewyn::test::prelude::*;

const HOLDING: &str = "{NoAI:1b,equipment:{mainhand:{id:'minecraft:totem_of_undying'}}}";

/// Ann on the floor. A command at step 2 is over long before a blow at step 30.
fn field() -> Scenario {
    Scenario::new().plugin_under_test().arena().player("Ann")
}

/// [`field`] with mobs that can be hurt: only a plugin that runs the mobs gives them health.
fn with_mobs() -> Scenario {
    field().sibling("fallow-mobs").mobs("fallow:mobs")
}

/// Says `word` to every player if `test` holds at `step`.
fn told(scenario: Scenario, step: u64, test: &str, word: &str) -> Scenario {
    scenario.console(step, &format!("execute if {test} run say {word}"))
}

/// What Ann hears, after the run.
fn heard(scenario: Scenario, steps: u64) -> String {
    let mut heard = String::new();
    scenario
        .steps(steps)
        .assert(|view| heard = view.messages("Ann").join("\n"));
    heard
}

/// `effect clear` tells Ann whether there was an effect to take away.
fn asks(scenario: Scenario, step: u64, who: &str, effect: &str) -> Scenario {
    let command = format!("effect clear {who} {effect}");
    scenario.at(step, "Ann", Action::Command(command))
}

#[test]
fn a_player_lives_and_loses_the_totem() {
    let scenario = field()
        .operator("Ann", 4)
        .console(2, "give Ann totem_of_undying")
        .console(30, "effect give Ann instant_damage 1 10");
    let scenario = asks(scenario, 40, "Ann", "regeneration");
    let (mut heard, mut held) = (String::new(), Vec::new());
    scenario.steps(45).assert(|view| {
        heard = view.messages("Ann").join("\n");
        let inventory = view.log().of_kind("inventory");
        held = inventory.iter().map(|o| o.value.clone()).collect();
    });
    let holding = held.iter().any(|window| window.contains("Stack"));
    let kept = held.last().is_some_and(|window| window.contains("Stack"));
    assert!(holding && !kept, "{held:?}");
    assert!(
        heard.contains("Removed effect regeneration from Ann"),
        "{heard}"
    );
    assert!(!heard.contains("death."), "{heard}");
}

/// Instant health is what hurts the undead.
#[test]
fn an_undead_mob_lives_without_regeneration() {
    let zombie = "@e[type=zombie,limit=1]";
    let mut scenario = with_mobs()
        .operator("Ann", 4)
        .console(2, &format!("summon zombie 2 64 2 {HOLDING}"))
        .console(30, &format!("effect give {zombie} instant_health 1 10"));
    scenario = told(scenario, 45, "entity @e[type=zombie]", "alive");
    scenario = asks(scenario, 46, zombie, "fire_resistance");
    scenario = asks(scenario, 48, zombie, "regeneration");
    let heard = heard(scenario, 52);
    assert!(heard.contains("alive"), "{heard}");
    let resisted = "Removed effect fire_resistance from Zombie";
    assert!(heard.contains(resisted), "{heard}");
    // The second ask, after regeneration, finds none.
    assert!(
        heard.contains("Target doesn't have the requested effect"),
        "{heard}"
    );
}

/// The same blow twice: the first takes the totem, so the second kills.
#[test]
fn a_mob_dies_once_its_totem_is_gone() {
    let cow = "@e[type=cow]";
    let blow = format!("effect give {cow} instant_damage 1 10");
    let mut scenario = with_mobs()
        .console(2, &format!("summon cow 2 64 2 {HOLDING}"))
        .console(30, &blow);
    scenario = told(scenario, 45, &format!("entity {cow}"), "saved");
    scenario = scenario
        .console(46, &format!("effect clear {cow}"))
        .console(50, &blow);
    scenario = told(scenario, 70, &format!("entity {cow}"), "alive");
    let heard = heard(scenario.console(71, "say done"), 75);
    assert!(heard.contains("saved"), "{heard}");
    assert!(heard.contains("done"), "{heard}");
    assert!(!heard.contains("alive"), "{heard}");
}

/// What Ann saw of the entities, for a failure to tell how far the death got: the drops come
/// when the cow dies, and its body goes a second later.
fn sighted(log: &ObservationLog) -> String {
    let seen = log.of_kind("entity").into_iter();
    let lines = seen.map(|o| format!("step {}: {}", o.step, o.value));
    lines.collect::<Vec<_>>().join("\n")
}

#[test]
fn the_void_still_kills() {
    let mut scenario = with_mobs()
        .watch_entities("Ann")
        .console(2, &format!("summon cow 2 -200 2 {HOLDING}"));
    scenario = told(scenario, 40, "entity @e[type=cow]", "alive");
    let (mut heard, mut sighted_all) = (String::new(), String::new());
    scenario.console(41, "say done").steps(45).assert(|view| {
        heard = view.messages("Ann").join("\n");
        sighted_all = sighted(view.log());
    });
    // Without this, a summon that fails passes the test.
    assert!(sighted_all.contains("cow "), "no cow\n{heard}");
    assert!(heard.contains("done"), "{heard}\n{sighted_all}");
    assert!(!heard.contains("alive"), "{heard}\n{sighted_all}");
}
