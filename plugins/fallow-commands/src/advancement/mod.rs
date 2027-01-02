//! `/advancement`, with vanilla's messages.

mod name;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use orewyn::prelude::*;

use crate::common::{Said, full_id};

/// Whether `/advancement` gives or takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvancementAction {
    /// `grant`.
    Grant,
    /// `revoke`.
    Revoke,
}

/// Which advancements a command changes, by their ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvancementScope<'a> {
    /// `only`: the advancement itself.
    Only(&'a str),
    /// `from`: the advancement and all below it.
    From(&'a str),
    /// `through`: all above it, itself and all below it.
    Through(&'a str),
    /// `until`: all above it and itself.
    Until(&'a str),
    /// `everything`.
    Everything,
}

fn find<'a>(all: &'a [ListedAdvancement], id: &str) -> Result<&'a ListedAdvancement, Error> {
    let id = full_id(id);
    all.iter()
        .find(|a| a.id == id)
        .ok_or_else(|| Error::from(format!("Unknown advancement '{id}'")))
}

/// Adds everything above `node`, the top first.
fn above(all: &[ListedAdvancement], node: &ListedAdvancement, found: &mut Vec<String>) {
    let start = found.len();
    let mut parent = node.parent.as_deref();
    // Bounded by the size of the tree, so a loop in a data pack ends.
    while let Some(id) = parent.filter(|_| found.len() - start < all.len()) {
        found.push(id.into());
        parent = find(all, id).ok().and_then(|a| a.parent.as_deref());
    }
    found[start..].reverse();
}

/// Adds everything below `id`.
fn below<'a>(all: &'a [ListedAdvancement], id: &'a str, found: &mut Vec<String>) {
    let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for a in all {
        if let Some(parent) = &a.parent {
            children.entry(parent).or_default().push(&a.id);
        }
    }
    // A loop in a data pack ends: each is looked at once.
    let mut seen: BTreeSet<&str> = found.iter().map(String::as_str).collect();
    let mut next = vec![id];
    let mut at = 0;
    let mut new = Vec::new();
    while let Some(&parent) = next.get(at) {
        at += 1;
        for &child in children.get(parent).into_iter().flatten() {
            if seen.insert(child) {
                new.push(String::from(child));
                next.push(child);
            }
        }
    }
    found.extend(new);
}

fn chosen(all: &[ListedAdvancement], scope: AdvancementScope<'_>) -> Result<Vec<String>, Error> {
    let (id, parents, children) = match scope {
        AdvancementScope::Everything => return Ok(all.iter().map(|a| a.id.clone()).collect()),
        AdvancementScope::Only(id) => (id, false, false),
        AdvancementScope::From(id) => (id, false, true),
        AdvancementScope::Through(id) => (id, true, true),
        AdvancementScope::Until(id) => (id, true, false),
    };
    let node = find(all, id)?;
    let mut found = Vec::new();
    if parents {
        above(all, node, &mut found);
    }
    found.push(node.id.clone());
    if children {
        below(all, &node.id, &mut found);
    }
    Ok(found)
}

/// The most advancements that one host call takes.
const AT_ONCE: usize = 8192;

/// Gives or takes whole advancements. How many advancements of players that changes.
fn change(
    ctx: &mut Ctx,
    action: AdvancementAction,
    who: &[PlayerHandle],
    ids: &[String],
) -> Result<usize, Error> {
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut changed = 0;
    for ids in ids.chunks(AT_ONCE) {
        changed += match action {
            AdvancementAction::Grant => ctx.grant_advancements(who, ids)?,
            AdvancementAction::Revoke => ctx.revoke_advancements(who, ids)?,
        } as usize;
    }
    Ok(changed)
}

/// The players of a message: the name of one, or how many.
fn named(ctx: &mut Ctx, who: &[PlayerHandle]) -> Result<String, Error> {
    Ok(match who {
        [one] => ctx.player_name(*one)?,
        many => format!("{} players", many.len()),
    })
}

/// What a message is about: a success names it with `shown`, and a refusal, which holds
/// only plain words, with `plain`.
struct What {
    shown: Text,
    plain: String,
    /// Whether a refusal says "them" of it.
    many: bool,
}

/// The answer, whose success starts with vanilla's "Granted" or "Revoked".
fn answer(action: AdvancementAction, changed: usize, what: What, who: &str) -> Result<Said, Error> {
    let (did, verb, to, has) = match action {
        AdvancementAction::Grant => ("Granted", "grant", "to", "already have"),
        AdvancementAction::Revoke => ("Revoked", "revoke", "from", "don't have"),
    };
    if changed == 0 {
        let they = if what.many { "them" } else { "it" };
        let plain = what.plain;
        return Err(Error::from(format!(
            "Couldn't {verb} {plain} {to} {who} as they {has} {they}"
        )));
    }
    let said = Text::plain(format!("{did} "))
        .then(what.shown)
        .then(text!(" {to} {who}"));
    Ok(Said::new(said, changed))
}

/// `/advancement grant|revoke ... only|from|through|until|everything`.
///
/// The result counts each advancement of each player that changed.
///
/// # Errors
///
/// When there is no such advancement or player, or nothing changes.
pub fn change_advancements(
    ctx: &mut Ctx,
    action: AdvancementAction,
    who: &[PlayerHandle],
    scope: AdvancementScope<'_>,
) -> Result<Said, Error> {
    let all = ctx.advancements()?;
    let ids = chosen(&all, scope)?;
    let changed = change(ctx, action, who, &ids)?;
    let what = match ids.as_slice() {
        [one] => What {
            shown: Text::plain("the advancement ").then(name::of(one)),
            plain: format!("advancement {one}"),
            many: false,
        },
        many => {
            let count = format!("{} advancements", many.len());
            What {
                shown: Text::plain(count.clone()),
                plain: count,
                many: true,
            }
        }
    };
    let to = named(ctx, who)?;
    answer(action, changed, what, &to)
}

/// `/advancement grant|revoke ... only <advancement> <criterion>`.
///
/// The result counts the players that changed.
///
/// # Errors
///
/// When there is no such advancement, criterion or player, or nothing changes.
pub fn change_criterion(
    ctx: &mut Ctx,
    action: AdvancementAction,
    who: &[PlayerHandle],
    id: &str,
    criterion: &str,
) -> Result<Said, Error> {
    let all = ctx.advancements()?;
    let node = find(&all, id)?;
    if !node.criteria.iter().any(|c| c == criterion) {
        let id = &node.id;
        return Err(Error::from(format!(
            "The advancement {id} does not contain the criterion '{criterion}'"
        )));
    }
    let mut changed = 0;
    for &player in who {
        let now = ctx.advancement(player, &node.id)?;
        let has = now
            .criteria
            .iter()
            .any(|(name, at)| name == criterion && at.is_some());
        match action {
            AdvancementAction::Grant if !has => {
                ctx.grant_criterion(player, &node.id, criterion)?;
            }
            AdvancementAction::Revoke if has => {
                ctx.revoke_criterion(player, &node.id, criterion)?;
            }
            _ => continue,
        }
        changed += 1;
    }
    let start = format!("criterion '{criterion}' of advancement ");
    let what = What {
        plain: format!("{start}{}", node.id),
        shown: Text::plain(start).then(name::of(&node.id)),
        many: false,
    };
    let to = named(ctx, who)?;
    answer(action, changed, what, &to)
}
