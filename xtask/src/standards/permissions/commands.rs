//! The permission of each `#[orewyn::command]`, named as Orewyn names it.

use anyhow::{Context, Result, bail};
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Attribute, Expr, Lit, Token};

use super::Permissions;

/// The namespace of the parts.
const VENDOR: &str = "fallow";

/// What the attribute says.
#[derive(Default)]
struct Command {
    words: String,
    level: u8,
    permission: Option<String>,
    alias: Option<String>,
}

/// Adds the permissions of the commands of one file.
pub(super) fn declared(text: &str, out: &mut Permissions) -> Result<()> {
    let mut found = Found::default();
    found.visit_file(&syn::parse_file(text)?);
    for attribute in found.0 {
        add(&command(&attribute)?, out);
    }
    Ok(())
}

/// The command attributes of a file.
#[derive(Default)]
struct Found(Vec<Attribute>);

impl<'a> Visit<'a> for Found {
    fn visit_attribute(&mut self, attribute: &'a Attribute) {
        let path = attribute
            .path()
            .segments
            .iter()
            .map(|s| s.ident.to_string());
        if path.eq(["orewyn", "command"]) {
            self.0.push(attribute.clone());
        }
    }
}

fn command(attribute: &Attribute) -> Result<Command> {
    let args = attribute.parse_args_with(Punctuated::<Expr, Token![,]>::parse_terminated)?;
    let mut args = args.iter();
    let syntax = args
        .next()
        .and_then(string)
        .context("a command with no syntax")?;
    let words: Vec<&str> = syntax
        .split_whitespace()
        .take_while(|word| !word.starts_with(['<', '[']))
        .collect();
    let mut out = Command {
        words: words.join(" "),
        ..Command::default()
    };
    for arg in args {
        let Expr::Assign(assign) = arg else {
            continue;
        };
        let Expr::Path(key) = &*assign.left else {
            bail!("{syntax}: an option with no name");
        };
        if key.path.is_ident("level") {
            out.level = number(&assign.right).context("a level that is no number")?;
        } else if key.path.is_ident("permission") {
            out.permission = string(&assign.right);
        } else if key.path.is_ident("alias") {
            out.alias = string(&assign.right);
        }
    }
    Ok(out)
}

fn string(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(lit) => match &lit.lit {
            Lit::Str(text) => Some(text.value()),
            _ => None,
        },
        _ => None,
    }
}

fn number(expr: &Expr) -> Option<u8> {
    match expr {
        Expr::Lit(lit) => match &lit.lit {
            Lit::Int(number) => number.base10_parse().ok(),
            _ => None,
        },
        _ => None,
    }
}

/// Adds one command. An alias has the permission of its command, and forms that share their
/// words share a permission: it is open to everyone when one form is.
fn add(command: &Command, out: &mut Permissions) {
    // A declared permission has its level in the manifest.
    let name = match &command.permission {
        Some(name) => name.clone(),
        None => format!("{VENDOR}:command.{}", command.words.replace(' ', ".")),
    };
    let new = !out.contains_key(&name);
    let permission = out.entry(name).or_default();
    if command.permission.is_none() {
        permission.level = if new {
            command.level
        } else {
            permission.level.min(command.level)
        };
    }
    permission.allows.insert(format!("`/{}`", command.words));
    if let Some(alias) = &command.alias {
        let mut words = command.words.split(' ').skip(1).collect::<Vec<_>>();
        words.insert(0, alias);
        permission.allows.insert(format!("`/{}`", words.join(" ")));
    }
}
