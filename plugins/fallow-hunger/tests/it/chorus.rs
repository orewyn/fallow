//! An eaten chorus fruit teleports and is heard, unless a plugin keeps the player where they
//! are. Its cooldown starts either way.

use orewyn::test::{Action, Scenario, View};

/// Ann eats a fruit.
fn eating() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .operator("Ann", 2)
        .console(1, "give Ann chorus_fruit")
        .at(10, "Ann", Action::UseItem(0.0, 0.0))
        .steps(50)
}

fn seen(view: &View, kind: &str) -> Vec<(u64, String)> {
    let of_kind = view.log().of_kind(kind);
    of_kind
        .into_iter()
        .map(|o| (o.step, o.value.clone()))
        .collect()
}

/// The places that Ann was teleported to after the join.
fn jumps(view: &View) -> Vec<[f64; 3]> {
    seen(view, "teleport")
        .into_iter()
        .filter(|(step, _)| *step > 10)
        .map(|(_, value)| {
            let place = value.split(' ').next().unwrap_or_default();
            let mut axes = place.split(',').map(|v| v.parse().unwrap());
            std::array::from_fn(|_| axes.next().unwrap())
        })
        .collect()
}

fn heard(view: &View) -> bool {
    seen(view, "sound")
        .iter()
        .any(|(_, value)| value.contains("item.chorus_fruit.teleport"))
}

#[test]
fn a_chorus_fruit_teleports_nearby_with_a_sound() {
    eating().assert(|view| {
        let jumps = jumps(view);
        let [to] = jumps.as_slice() else {
            panic!("{jumps:?}");
        };
        // The arena's player stands at 0.5, 64, 0.5.
        assert!((to[0] - 0.5).abs() <= 8.0, "{to:?}");
        assert!((to[1] - 64.0).abs() <= 8.0, "{to:?}");
        assert!((to[2] - 0.5).abs() <= 8.0, "{to:?}");
        assert!(heard(view), "{:?}", seen(view, "sound"));
    });
}

#[test]
fn another_plugin_can_keep_the_player_where_they_are() {
    eating().sibling("fallow-example-anchor").assert(|view| {
        assert!(jumps(view).is_empty(), "{:?}", jumps(view));
        assert!(!heard(view), "{:?}", seen(view, "sound"));
    });
}
