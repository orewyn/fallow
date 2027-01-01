//! `/help`, as the instance's own answers it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use orewyn::cmd::CommandInfo;

/// Whether a way to write a command goes the way of the words typed after its name. A
/// choice is written `(a|b)` and any other argument `<name>`, which any word stands for.
fn leads(way: &str, path: &[&str]) -> bool {
    let mut parts = way.split_whitespace();
    path.iter().all(|word| {
        parts.next().is_some_and(|part| {
            if part.starts_with('<') {
                return true;
            }
            let choices = part.strip_prefix('(').and_then(|p| p.strip_suffix(')'));
            choices.map_or(part == *word, |all| all.split('|').any(|c| c == *word))
        })
    })
}

/// The lines of `/help [command]` for the commands that the sender can run: a line for each
/// way to write one. `asked` is what was typed after `help`: nothing, a name or an alias,
/// and words that narrow the ways. `None` when no command matches.
#[must_use]
pub fn help_lines(commands: &[CommandInfo], asked: &str) -> Option<String> {
    let mut path = asked.split_whitespace();
    let only = path.next();
    let path: Vec<&str> = path.collect();
    let called = |c: &&CommandInfo| {
        only.is_none_or(|name| c.name == name || c.aliases.iter().any(|a| a == name))
    };
    let lines: Vec<String> = commands
        .iter()
        .filter(called)
        .flat_map(|c| {
            let ways = c.ways.iter().filter(|way| leads(way, &path));
            ways.map(|way| String::from(format!("/{} {way}", c.name).trim_end()))
        })
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}
