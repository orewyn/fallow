//! What the player of a case saw after each step, and the effects that it has at the end: as
//! the recording says, and as the instance showed it.

use orewyn::test::prelude::*;
use serde_json::Value;

use crate::case::Case;
use crate::script::{Look, PLAYER};

/// What a player sees after one step.
#[derive(Debug, Default, PartialEq, Eq)]
struct Shown {
    level: i64,
    /// Slot, item, count and damage of each stack of the open screen.
    screen: Option<Vec<[i64; 4]>>,
    /// The properties of the screen that the case names.
    data: Vec<(i64, i64)>,
    /// Item and count of the items that dropped, for a step that lets time pass.
    drops: Vec<(i64, i64)>,
}

/// What differs from vanilla, at the first step where something does, and in the effects.
pub(crate) fn differences(
    view: &View,
    case: &Case,
    looks: &[Look],
    item_id: &dyn Fn(&str) -> i32,
) -> Vec<String> {
    let mut wrong = effects(view, case);
    if case.player.is_none() {
        return wrong;
    }
    let vanilla = case.recording["player"].as_array().unwrap();
    assert_eq!(
        vanilla.len(),
        case.steps.len(),
        "the case needs a new recording"
    );
    let mut open = None;
    let step = case.steps.iter().zip(vanilla).enumerate();
    for (number, ((action, _), vanilla)) in step {
        let [before, now] = [looks[number].step, looks[number + 1].step];
        match action["do"].as_str().unwrap() {
            "interact" => open = Some(before),
            "close" => open = None,
            _ => {}
        }
        let passes = action["do"] == "step";
        let want = recorded(vanilla, case, passes, item_id);
        let got = shown(view, case, open, [before, now], passes);
        if want != got {
            wrong.push(format!(
                "step {}: shows {got:?}, vanilla {want:?}",
                number + 1
            ));
            break;
        }
    }
    wrong
}

fn recorded(vanilla: &Value, case: &Case, passes: bool, item_id: &dyn Fn(&str) -> i32) -> Shown {
    let number = |value: &Value| value.as_i64().unwrap();
    let id = |value: &Value| i64::from(item_id(value.as_str().unwrap()));
    let list = |key: &str| vanilla[key].as_array().into_iter().flatten();
    let screen = vanilla.get("screen").map(|_| {
        list("screen")
            .map(|s| [number(&s[0]), id(&s[1]), number(&s[2]), number(&s[3])])
            .collect()
    });
    let data = list("data")
        .map(|d| (number(&d[0]), number(&d[1])))
        .filter(|(property, _)| case.data.contains(property))
        .collect();
    let drops = list("drops").filter(|_| passes);
    let mut drops: Vec<(i64, i64)> = drops.map(|d| (id(&d[0]), number(&d[1]))).collect();
    drops.sort_unstable();
    Shown {
        level: number(&vanilla["level"]),
        screen,
        data,
        drops,
    }
}

/// What the instance showed up to the look in `now`; `open` is the step of the screen that is
/// open.
fn shown(
    view: &View,
    case: &Case,
    open: Option<u64>,
    [before, now]: [u64; 2],
    passes: bool,
) -> Shown {
    let log = view.log();
    let since = |kind: &str, from: u64| {
        let seen = log.of_kind(kind).into_iter();
        seen.filter(move |o| (from..=now).contains(&o.step))
            .map(|o| numbers(&o.value))
    };
    let level = since("experience", 0).last().map_or(0, |n| n[0]);
    // Window 0 is the player's own inventory.
    let screen = open.and_then(|open| since("inventory", open).filter(|n| n[0] != 0).last());
    // The window, then slot, item, count and damage of each stack.
    let screen = screen.map(|screen| {
        let stacks = screen.get(1..).unwrap_or_default().chunks_exact(4);
        stacks.map(|s| [s[0], s[1], s[2], s[3]]).collect()
    });
    let mut data = std::collections::BTreeMap::new();
    if let Some(open) = open {
        for entry in since("screen-data", open) {
            if case.data.contains(&entry[0]) {
                data.insert(entry[0], entry[1]);
            }
        }
    }
    let drops = since("item-entity", before + 1).filter(|_| passes);
    // `1 of item 2`
    let mut drops: Vec<(i64, i64)> = drops.map(|n| (n[1], n[0])).collect();
    drops.sort_unstable();
    Shown {
        level,
        screen,
        data: data.into_iter().collect(),
        drops,
    }
}

/// The numbers of an observation, in order.
fn numbers(value: &str) -> Vec<i64> {
    value
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// Each effect of the case that the player has in one game and not in the other.
fn effects(view: &View, case: &Case) -> Vec<String> {
    let held = case.recording["effects"].as_array().into_iter().flatten();
    let held: Vec<&str> = held.filter_map(Value::as_str).collect();
    let messages = view.messages(PLAYER);
    let wrong = case.effects.iter().filter_map(|effect| {
        let removed = format!("Removed effect {effect} ");
        let has = messages.iter().any(|m| m.starts_with(&removed));
        let want = held.contains(&effect.as_str());
        (has != want).then(|| format!("{effect}: held {has}, vanilla {want}; {messages:?}"))
    });
    wrong.collect()
}
