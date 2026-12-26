//! The recorded cases of vanilla against the rules. The effects of food are orewyn's, so
//! only the recordings without them are here, and of effects only hunger.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use fallow_hunger::{Difficulty, Food, FoodData, Living, Travel, food, peaceful_regeneration};

const DIFFICULTIES: [(&str, Difficulty); 4] = [
    ("peaceful", Difficulty::Peaceful),
    ("easy", Difficulty::Easy),
    ("normal", Difficulty::Normal),
    ("hard", Difficulty::Hard),
];

fn read(path: &Path) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap()
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a float written as the shortest decimal"
)]
fn float(v: &Value) -> f32 {
    v.as_f64().unwrap() as f32
}

fn number(v: &Value) -> u64 {
    v.as_u64().unwrap()
}

/// One player of one run.
struct Player {
    living: Living,
    food: FoodData,
    /// The hunger effect: its amplifier and ticks left.
    hunger: Option<(u8, u64)>,
    /// The item in use and its ticks left.
    eating: Option<(&'static Food, u32)>,
}

impl Player {
    fn new(spec: &Value) -> Self {
        let mut data = FoodData {
            food: u32::try_from(number(&spec["food"])).unwrap(),
            saturation: float(&spec["saturation"]),
            ..FoodData::default()
        };
        if let Some(exhaustion) = spec.get("exhaustion") {
            data.exhaust(float(exhaustion));
        }
        Self {
            living: Living {
                health: float(&spec["health"]),
                max_health: 20.0,
            },
            hunger: None,
            food: data,
            eating: None,
        }
    }

    /// What the packets of a tick do, as `FoodOracle.act`.
    fn act(&mut self, action: &Value, tick: u64) {
        let at = number(&action["at"]);
        let until = action.get("until").map_or(at, number);
        let every = action.get("every").map_or(1, number);
        if tick < at || tick > until || !(tick - at).is_multiple_of(every) {
            return;
        }
        let travel = match action["do"].as_str().unwrap() {
            "eat" => return self.start_eating(action["item"].as_str().unwrap()),
            "effect" => {
                let amplifier = u8::try_from(number(&action["amplifier"])).unwrap();
                self.hunger = Some((amplifier, number(&action["ticks"])));
                return;
            }
            "jump" => return self.food.jump(action["sprinting"] == json!(true)),
            "walk" | "crouch" | "airborne" => return,
            "sprint" => Travel::Sprinting,
            "swim" => Travel::Swimming,
            "underwater" => Travel::Submerged,
            "wade" => Travel::Wading,
            other => panic!("unknown action {other}"),
        };
        let by = &action["by"];
        let by = [&by[0], &by[1], &by[2]].map(|v| v.as_f64().unwrap());
        self.food.travel(travel, by);
    }

    fn start_eating(&mut self, id: &str) {
        let item = food(id).unwrap_or_else(|| panic!("no food {id}"));
        if self.eating.is_none() && item.edible(&self.food, false) {
            self.eating = Some((item, item.ticks));
        }
    }

    /// One tick in vanilla's order: effects, the item in use, peaceful regeneration, food.
    fn tick(&mut self, tick: u64, difficulty: Difficulty, natural: bool) {
        if let Some((amplifier, left)) = self.hunger {
            self.food.exhaust(0.005 * f32::from(amplifier + 1));
            self.hunger = (left > 1).then_some((amplifier, left - 1));
        }
        if let Some((item, left)) = self.eating.take() {
            if left > 1 {
                self.eating = Some((item, left - 1));
            } else {
                self.food.eat(item.nutrition, item.saturation_modifier);
            }
        }
        if difficulty == Difficulty::Peaceful {
            peaceful_regeneration(&mut self.food, &mut self.living, tick, natural);
        }
        if let Some(starve) = self.food.tick(&mut self.living, difficulty, natural) {
            damage(&mut self.living, starve.0);
        }
    }

    /// As a row of the recording without its tick.
    fn row(&self) -> (u32, u32, u32, u32, bool) {
        (
            self.living.health.to_bits(),
            self.food.food,
            self.food.saturation.to_bits(),
            self.food.exhaustion.to_bits(),
            self.eating.is_some(),
        )
    }
}

fn damage(living: &mut Living, amount: f32) {
    living.health = (living.health - amount).max(0.0);
}

/// The first tick of a run that differs from the recording.
fn differs(spec: &Value, difficulty: Difficulty, rows: &[Value]) -> Option<String> {
    let natural = spec["natural_regeneration"] != json!(false);
    let mut player = Player::new(spec);
    let mut rows = rows.iter().peekable();
    let mut want = None;
    let mut last = None;
    for tick in 1..=number(&spec["ticks"]) {
        if player.living.health <= 0.0 {
            break;
        }
        for action in spec["actions"].as_array().unwrap() {
            player.act(action, tick);
        }
        player.tick(tick, difficulty, natural);
        let got = player.row();
        let recorded = rows.next_if(|r| number(&r[0]) == tick);
        if let Some(r) = recorded {
            want = Some((
                float(&r[1]).to_bits(),
                u32::try_from(number(&r[2])).unwrap(),
                float(&r[3]).to_bits(),
                float(&r[4]).to_bits(),
                r[5].as_bool().unwrap(),
            ));
        }
        // A recording has a row where something changes, and only there.
        if want != Some(got) || recorded.is_some() != (last != Some(got)) {
            let seen = (player.living.health, player.food, player.eating.is_some());
            return Some(format!("tick {tick}: {seen:?}, vanilla {recorded:?}"));
        }
        last = Some(got);
    }
    rows.next()
        .map(|r| format!("the run ends before vanilla's row {r}"))
}

#[test]
fn every_difficulty_starves_feeds_and_heals_as_vanilla_did() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vanilla/food");
    let mut names: Vec<_> = fs::read_dir(dir.join("cases"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    assert!(!names.is_empty());
    let mut wrong = Vec::new();
    for name in names {
        let file = name.to_string_lossy();
        let cases = read(&dir.join("cases").join(&name));
        let recording = read(&dir.join("recordings").join(&name));
        let cases = cases["cases"].as_array().unwrap();
        let seen = recording["cases"].as_array().unwrap();
        assert_eq!(cases.len(), seen.len(), "{file}: record it again");
        for (case, seen) in cases.iter().zip(seen) {
            assert_eq!(case, &seen["spec"], "{file}: record it again");
            for (key, difficulty) in DIFFICULTIES {
                let rows = seen["runs"][key].as_array().unwrap();
                if let Some(why) = differs(case, difficulty, rows) {
                    wrong.push(format!("{file}, {}, {key}: {why}", case["name"]));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
