//! Plays one case on an arena and compares the area that a player sees with vanilla's after
//! each step.

use std::collections::BTreeMap;

use orewyn::test::prelude::*;

use crate::case::{Blocks, Case, Pos, Seen, sorted, world};
use crate::items::{self, Items};
use crate::player;
use crate::script::{self, Look, PLAYER, SETTLE, Script};

/// The scenario of a case, and when it looks: after the setup and after each step of the
/// case.
fn scenario(case: &Case) -> (Scenario, Vec<Look>) {
    let start = Scenario::new().plugin_under_test().arena().player(PLAYER);
    let start = case.without.iter().fold(start, |s, part| s.without(part));
    // Orewyn has no command that gives levels: the plugin `fallow:commands` does. Its own
    // `/give` takes no components, so Orewyn's answers.
    let levels = case.player.as_ref().and_then(|p| p["levels"].as_u64());
    let start = if levels.is_some() {
        start
            .sibling("fallow-commands")
            .without("fallow:commands/give")
    } else {
        start
    };
    let start = match &case.mobs {
        Some(plugin) => start.mobs(plugin),
        None => start,
    };
    let start = case.siblings.iter().fold(start, |s, name| s.sibling(name));
    // Only an operator may take effects from itself.
    let start = if case.effects.is_empty() {
        start
    } else {
        start.operator(PLAYER, 2)
    };
    let mut script = Script {
        scenario: Some(start),
        step: 1,
    };
    script.console("gamerule random_tick_speed 0");
    script::enter(&mut script, case);
    script.wait(SETTLE);
    for (at, state) in &case.setup {
        let [x, y, z] = world(*at);
        script.console(&format!("setblock {x} {y} {z} {state} strict"));
    }
    let mut looks = vec![script.observe(case)];
    for (number, (action, _)) in case.steps.iter().enumerate() {
        if action["do"] == "ask" {
            script.ask(number, action);
        } else {
            script.act(action);
        }
        looks.push(script.observe(case));
    }
    script::clear_effects(&mut script, case);
    let steps = script.step;
    (script.scenario.unwrap().steps(steps), looks)
}

/// The area and the containers as the player saw them in each look.
fn seen(view: &View, case: &Case, looks: &[Look]) -> (Vec<Blocks>, Vec<Items>) {
    let mut blocks = vec![Blocks::new(); looks.len()];
    for observation in view.log().of_kind("block") {
        let look = looks.iter().position(|l| l.step == observation.step);
        let (at, state) = observation.value.split_once(' ').unwrap();
        let mut at = at.split(',').map(|v| v.parse::<i32>().unwrap());
        let origin = world([0; 3]);
        let at: Pos = [0, 1, 2].map(|i| at.next().unwrap() - origin[i]);
        blocks[look.unwrap()].insert(at, sorted(state));
    }
    let items = looks
        .iter()
        .map(|look| {
            let mut items = Items::new();
            for (&at, &open) in case.containers.iter().zip(&look.screens) {
                items::seen(view, at, open, &mut items);
            }
            items
        })
        .collect();
    (blocks, items)
}

/// What differs from vanilla, at the first step where something does.
pub(crate) fn play(case: &Case, item_id: &dyn Fn(&str) -> i32) -> Vec<String> {
    let (scenario, looks) = scenario(case);
    let mut blocks = Vec::new();
    let mut held = Vec::new();
    let mut wrong = Vec::new();
    scenario.assert(|view| {
        (blocks, held) = seen(view, case, &looks);
        wrong = player::differences(view, case, &looks, item_id);
        wrong.extend(answers(view, case));
    });
    wrong.extend(differences(case, &blocks));
    if !wrong.is_empty() {
        return wrong;
    }
    // Not after the setup: vanilla's game stands still then and the instance's runs.
    let vanilla = items::recorded(&case.recording, item_id);
    if !case.containers.is_empty() {
        assert_eq!(
            vanilla.len(),
            case.steps.len(),
            "the case needs a new recording"
        );
    }
    let after = vanilla.iter().zip(&held[1..]).enumerate();
    after
        .filter(|(_, (vanilla, got))| vanilla != got)
        .map(|(step, (vanilla, got))| {
            let step = step + 1;
            format!("step {step}: holds {got:?}, vanilla {vanilla:?}")
        })
        .take(1)
        .collect()
}

/// The first `ask` step whose answer is not vanilla's.
fn answers(view: &View, case: &Case) -> Option<String> {
    let said = view.messages(PLAYER);
    case.steps
        .iter()
        .enumerate()
        .find_map(|(number, (step, seen))| {
            let Seen::Answer(vanilla) = seen else {
                return None;
            };
            let got = said.iter().any(|m| m.contains(&script::met(number)));
            (got != *vanilla)
                .then(|| format!("step {}: {step} is {got}, vanilla {vanilla}", number + 1))
        })
}

fn differences(case: &Case, seen: &[Blocks]) -> Vec<String> {
    let mut want = seen[0].clone();
    // A position that the case ignores is placed, and not looked at.
    for (at, state) in case.setup.iter().filter(|(at, _)| case.area.contains(at)) {
        let got = want.get(at);
        // The case may leave properties of a state out, which then have their defaults.
        let name = state.split(['[', '{']).next().unwrap();
        let placed = got.is_some_and(|got| got.starts_with(name));
        if !placed {
            return vec![format!(
                "the setup did not place {state} at {at:?}: {got:?}"
            )];
        }
    }
    for (number, ((_, vanilla), got)) in case.steps.iter().zip(&seen[1..]).enumerate() {
        let wrong = match vanilla {
            Seen::Answer(_) => Vec::new(),
            Seen::Changes(changes) => {
                want.extend(changes.clone());
                compare(got, &want)
            }
            Seen::Outcomes(outcomes) => {
                let wrong = strange(&want, got, outcomes);
                want.clone_from(got);
                wrong
            }
        };
        if !wrong.is_empty() {
            let number = number + 1;
            return wrong
                .iter()
                .map(|w| format!("step {number}: {w}"))
                .collect();
        }
    }
    Vec::new()
}

fn compare(got: &Blocks, want: &Blocks) -> Vec<String> {
    want.iter()
        .filter(|(at, state)| got.get(*at) != Some(*state))
        .map(|(at, state)| format!("{at:?} is {:?}, vanilla {state}", got.get(at)))
        .collect()
}

/// A state with the age of a flame taken out. The test's flames tick on while it looks, and
/// vanilla's stand still.
fn ageless(state: &str) -> String {
    match state.split_once("age=") {
        Some((before, after)) if state.starts_with("minecraft:fire[") => {
            let rest = after.trim_start_matches(|c: char| c.is_ascii_digit());
            format!("{before}age=0{rest}")
        }
        _ => state.to_owned(),
    }
}

/// After many random ticks each block is as before or as in some outcome of vanilla, and
/// where vanilla changed something, something changed.
fn strange(before: &Blocks, got: &Blocks, outcomes: &[Blocks]) -> Vec<String> {
    let mut allowed: BTreeMap<Pos, Vec<String>> = BTreeMap::new();
    for (at, state) in outcomes.iter().flatten() {
        allowed.entry(*at).or_default().push(ageless(state));
    }
    let mut wrong: Vec<String> = got
        .iter()
        .filter(|(at, state)| before.get(*at) != Some(*state))
        .filter(|(at, state)| {
            !allowed
                .get(*at)
                .is_some_and(|a| a.contains(&ageless(state)))
        })
        .map(|(at, state)| format!("{at:?} became {state}, which vanilla never had"))
        .collect();
    if !allowed.is_empty() && got == before {
        wrong.push("nothing changed, and in vanilla something did".to_owned());
    }
    wrong
}
