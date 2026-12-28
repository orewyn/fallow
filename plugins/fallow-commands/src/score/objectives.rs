//! `/scoreboard objectives`.

use alloc::format;

use orewyn::prelude::*;
use orewyn::scoreboard::{DisplaySlot, Objective};

use super::criteria::Criterion;
use super::kept::Meta;
use super::{Listed, ScoreStore};
use crate::common::{COLORS, Said, unchanged};

/// The most objectives that the instance holds.
const MOST: usize = 256;

/// What `objectives modify` changes.
#[derive(Debug, Clone, Copy)]
pub enum Modify<'a> {
    /// `displayname`, as a text component.
    DisplayName(&'a str),
    /// `rendertype`, where `true` is `hearts`.
    Hearts(bool),
}

impl<'a> Modify<'a> {
    /// The option `displayname` or `rendertype` with its value.
    ///
    /// # Errors
    ///
    /// When the value of `rendertype` is neither `hearts` nor `integer`.
    pub fn parse(option: &str, value: &'a str) -> Result<Self, Error> {
        match (option, value) {
            ("displayname", _) => Ok(Self::DisplayName(value)),
            ("rendertype", "hearts") => Ok(Self::Hearts(true)),
            ("rendertype", "integer") => Ok(Self::Hearts(false)),
            _ => Err(Error::from(format!("Unknown value '{value}' of {option}"))),
        }
    }
}

/// The display slot that vanilla calls `name`.
///
/// # Errors
///
/// When there is no such slot.
pub fn slot(name: &str) -> Result<DisplaySlot, Error> {
    let found = match name {
        "list" => Some(DisplaySlot::List),
        "sidebar" => Some(DisplaySlot::Sidebar),
        "below_name" => Some(DisplaySlot::BelowName),
        _ => name
            .strip_prefix("sidebar.team.")
            .filter(|color| COLORS.contains(color))
            .map(|color| DisplaySlot::TeamSidebar(color.into())),
    };
    found.ok_or_else(|| Error::from(format!("Unknown display slot '{name}'")))
}

impl ScoreStore {
    fn write(&mut self, ctx: &mut Ctx, name: &str, listed: Listed) -> Result<(), Error> {
        let objective = Objective {
            title: listed.title.clone(),
            hearts: listed.hearts,
            trigger: listed.trigger,
        };
        ctx.set_objective(name, &objective)?;
        let written = self.written(ctx);
        written.objectives.insert(name.into(), Some(listed));
        Ok(())
    }

    /// `objectives add <objective> <criteria> [displayName]`.
    ///
    /// # Errors
    ///
    /// When the objective is there, the criterion is unknown, the instance is full, or the
    /// criterion counts and the world that keeps it is missing.
    pub fn add_objective(
        &mut self,
        ctx: &mut Ctx,
        name: &str,
        criterion: &str,
        title: Option<&str>,
    ) -> Result<Said, Error> {
        let parsed = Criterion::parse(criterion)?;
        let listed = self.listed(ctx)?;
        if listed.contains_key(name) {
            return Err(Error::new("An objective already exists by that name"));
        }
        if listed.len() >= MOST {
            return Err(Error::from(format!(
                "The instance holds at most {MOST} objectives"
            )));
        }
        let parsed_title = match title {
            Some(component) => ctx.parse_text(component)?,
            None => Text::plain(name),
        };
        let counts = !matches!(parsed, Criterion::Dummy | Criterion::Trigger);
        let meta = Meta {
            criterion: if counts {
                criterion.into()
            } else {
                String::new()
            },
            title: title.unwrap_or_default().into(),
        };
        let kept = self.keep(ctx, name, Some(meta));
        // Only a criterion that counts needs the world. A display name loses its colours
        // without it.
        if counts {
            kept?;
        }
        let objective = Listed {
            title: parsed_title,
            hearts: parsed == Criterion::Health,
            trigger: parsed == Criterion::Trigger,
        };
        let said = text!("Created new objective ").then(objective.shown());
        self.write(ctx, name, objective)?;
        Ok(Said::new(said, listed.len() + 1))
    }

    /// `objectives remove <objective>`.
    ///
    /// # Errors
    ///
    /// When there is no such objective.
    pub fn remove_objective(&mut self, ctx: &mut Ctx, name: &str) -> Result<Said, Error> {
        let mut listed = self.listed(ctx)?;
        let objective = self.objective(ctx, name)?;
        listed.remove(name);
        ctx.remove_objective(name)?;
        // What is left of a removed objective counts nothing.
        let _ = self.keep(ctx, name, None);
        let written = self.written(ctx);
        written.objectives.insert(name.into(), None);
        written.scores.retain(|(of, _), _| of != name);
        let said = text!("Removed objective ").then(objective.shown());
        Ok(Said::new(said, listed.len()))
    }

    /// `objectives list`.
    ///
    /// # Errors
    ///
    /// When a permission is missing.
    pub fn list_objectives(&mut self, ctx: &mut Ctx) -> Result<Said, Error> {
        let listed = self.listed(ctx)?;
        let count = listed.len();
        if count == 0 {
            return Ok(Said::new(text!("There are no objectives"), 0));
        }
        let mut said = text!("There are {count} objective(s): ");
        for (at, objective) in listed.values().enumerate() {
            if at > 0 {
                said = said.then(text!(", "));
            }
            said = said.then(objective.shown());
        }
        Ok(Said::new(said, count))
    }

    /// `objectives modify <objective> displayname|rendertype <value>`.
    ///
    /// # Errors
    ///
    /// When there is no such objective or the value is not allowed.
    pub fn modify_objective(
        &mut self,
        ctx: &mut Ctx,
        name: &str,
        change: Modify<'_>,
    ) -> Result<Said, Error> {
        let mut objective = self.objective(ctx, name)?;
        let said = match change {
            Modify::DisplayName(component) => {
                objective.title = ctx.parse_text(component)?;
                let mut meta = self.meta(ctx).get(name).cloned().unwrap_or_default();
                meta.title = component.into();
                // Without the world the name loses its colours in later changes.
                let _ = self.keep(ctx, name, Some(meta));
                text!("Changed the display name of {name} to ").then(objective.shown())
            }
            Modify::Hearts(hearts) => {
                objective.hearts = hearts;
                text!("Changed the render type of objective ").then(objective.shown())
            }
        };
        self.write(ctx, name, objective)?;
        Ok(Said::new(said, 0))
    }

    /// `objectives setdisplay <slot> [objective]`.
    ///
    /// # Errors
    ///
    /// When there is no such slot or objective, or nothing would change.
    pub fn set_display(
        &mut self,
        ctx: &mut Ctx,
        place: &str,
        name: Option<&str>,
    ) -> Result<Said, Error> {
        let at = slot(place)?;
        let now = match self.written(ctx).slots.get(place) {
            Some(written) => written.clone(),
            None => ctx.score_display(&at)?,
        };
        let said = if let Some(name) = name {
            let objective = self.objective(ctx, name)?;
            if now.as_deref() == Some(name) {
                return Err(unchanged(
                    "That display slot is already showing that objective",
                ));
            }
            ctx.set_score_display(&at, name)?;
            text!("Set display slot {place} to show objective ").then(objective.shown())
        } else {
            if now.is_none() {
                return Err(unchanged("That display slot is already empty"));
            }
            ctx.clear_score_display(&at)?;
            text!("Cleared any objectives in display slot {place}")
        };
        let written = self.written(ctx);
        written.slots.insert(place.into(), name.map(String::from));
        Ok(Said::new(said, 0))
    }
}
