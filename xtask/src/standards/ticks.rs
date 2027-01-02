//! A plugin that is called in every tick costs processor time on an idle server
//! (`docs/design/coding-standards.md`, "Sleeping ticks"): its tick sleeps while nobody is
//! online, and it starts no timer of one tick with the instance.

use toml::{Table, Value};

use super::sources::Source;

const TICK: &str = "orewyn:instance/tick";
const SLEEPS: &str = "players-online";
/// A comment that states why one tick system or timer runs with nobody online.
const REASON: &str = "// every tick:";

/// Reports the tick systems that never sleep and the one-tick timers of `#[orewyn::start]`.
/// `manifest` is that of the package with every plugin.
pub(super) fn check(sources: &[Source], manifest: &str, problems: &mut Vec<String>) {
    let sleepers = sleepers(manifest);
    let plugins = sources
        .iter()
        .filter(|s| s.path.starts_with("plugins/") && s.path.contains("/src/plugin"));
    for source in plugins {
        problems.extend(problems_of(source, &sleepers));
    }
}

/// The IDs of the plugins whose tick sleeps while nobody is online.
fn sleepers(manifest: &str) -> Vec<String> {
    let Ok(table) = toml::from_str::<Table>(manifest) else {
        return Vec::new();
    };
    let plugins = table.get("plugin").and_then(Value::as_array);
    let sleeps = |plugin: &&Value| {
        let tick = plugin.get("events").and_then(|e| e.get(TICK));
        tick.and_then(|t| t.get("when")).and_then(Value::as_str) == Some(SLEEPS)
    };
    let id = |plugin: &Value| plugin.get("id")?.as_str().map(str::to_owned);
    plugins
        .into_iter()
        .flatten()
        .filter(sleeps)
        .filter_map(id)
        .collect()
}

fn problems_of(source: &Source, sleepers: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let (mut id, mut in_start, mut excused) = ("", false, false);
    for (number, line) in source.text.lines().enumerate() {
        let code = line.trim();
        let at = format!("{}:{}", source.path, number + 1);
        if let Some(rest) = code.strip_prefix("#[orewyn::handlers(id = \"") {
            id = rest.split('"').next().unwrap_or_default();
        }
        excused |= code.starts_with(REASON);
        if code == "#[orewyn::tick]" && !excused && !sleepers.iter().any(|s| s == id) {
            out.push(format!(
                "{at}: the tick of {id} never sleeps: give `[plugin.events.\"{TICK}\"]` \
                 `when = \"{SLEEPS}\"`, or say why in a `{REASON}` comment"
            ));
        }
        if code == "#[orewyn::start]" {
            in_start = true;
        } else if line == "    }" {
            in_start = false;
        }
        if in_start && !excused && code.contains(".every(") && code.contains(", 1)") {
            out.push(format!(
                "{at}: a timer of one tick that starts with the instance: use `#[orewyn::tick]`, \
                 or say why in a `{REASON}` comment"
            ));
        }
        // A reason covers the next line of code that is no attribute or comment.
        excused &= code.starts_with("//") || code.starts_with("#[");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = "[[plugin]]\nid = \"a:quiet\"\n\
        [plugin.events.\"orewyn:instance/tick\"]\nwhen = \"players-online\"\n";

    fn found(text: &str) -> usize {
        let path = "plugins/a/src/plugin.rs".to_owned();
        let source = Source {
            path,
            text: text.to_owned(),
        };
        let mut problems = Vec::new();
        check(&[source], MANIFEST, &mut problems);
        problems.len()
    }

    #[test]
    fn a_tick_that_never_sleeps_needs_a_reason() {
        let loud = "#[orewyn::handlers(id = \"a:loud\")]\nimpl A {\n    #[orewyn::tick]\n";
        assert_eq!(found(loud), 1);
        assert_eq!(found(&loud.replace("a:loud", "a:quiet")), 0);
        let told = loud.replace("    #[", "    // every tick: a clock.\n    #[");
        assert_eq!(found(&told), 0);
    }

    #[test]
    fn a_timer_of_one_tick_in_start_needs_a_reason() {
        let start = "    #[orewyn::start]\n    fn start(&mut self, ctx: &mut Ctx) {\n        \
                     ctx.every(\"a\", 1);\n    }\n";
        assert_eq!(found(start), 1);
        assert_eq!(found(&start.replace(", 1)", ", 100)")), 0);
        assert_eq!(
            found(&start.replace("orewyn::start", "orewyn::command_ran")),
            0
        );
    }
}
