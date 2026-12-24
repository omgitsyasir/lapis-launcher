//! The details form as text, and what saving it changes.
//!
//! A field the player did not touch keeps what the record holds now, even if it changed since
//! the form was filled. A field put back to the store's value follows the store again.

use std::collections::BTreeSet;

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
use lapis_domain::{CompletionStatus, GameEntity, GameLink, check_title};
use lapis_engine::UserDetailsInput;

use crate::logic::user_details::user_details_input;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    Title,
    SortTitle,
    Description,
    Developers,
    Publishers,
    Genres,
    Tags,
    Released,
    Hours,
    Plays,
    LastPlayed,
}

impl Field {
    pub const ALL: [Field; 11] = [
        Field::Title,
        Field::SortTitle,
        Field::Description,
        Field::Developers,
        Field::Publishers,
        Field::Genres,
        Field::Tags,
        Field::Released,
        Field::Hours,
        Field::Plays,
        Field::LastPlayed,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Field::Title => "edit.title",
            Field::SortTitle => "edit.sort",
            Field::Description => "edit.description",
            Field::Developers => "edit.developers",
            Field::Publishers => "edit.publishers",
            Field::Genres => "edit.genres",
            Field::Tags => "edit.tags",
            Field::Released => "edit.released",
            Field::Hours => "edit.hours",
            Field::Plays => "edit.plays",
            Field::LastPlayed => "edit.last",
        }
    }
}

/// Every text of the form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub texts: [String; Field::ALL.len()],
    pub links: Vec<GameLink>,
    pub status: CompletionStatus,
    pub hidden: bool,
}

impl Draft {
    pub fn text(&self, field: Field) -> &str {
        &self.texts[field as usize]
    }

    /// What the game shows now: the player's own values over the store's.
    pub fn of(game: &GameEntity) -> Draft {
        let user = &game.user;
        let mut draft = Draft::store(game);
        let mut own = |field: Field, text: Option<String>| {
            if let Some(text) = text {
                draft.texts[field as usize] = text;
            }
        };
        own(Field::SortTitle, user.sort_title.clone());
        own(Field::Description, user.description.clone());
        own(Field::Developers, user.developers.as_deref().map(joined));
        own(Field::Publishers, user.publishers.as_deref().map(joined));
        own(Field::Genres, user.genres.as_deref().map(joined));
        own(Field::Tags, user.tags.as_deref().map(joined));
        own(Field::Released, user.released_on.map(|d| d.to_string()));
        own(Field::Hours, user.playtime_seconds_override.map(hours));
        own(
            Field::Plays,
            user.play_count_override.map(|n| n.to_string()),
        );
        own(Field::LastPlayed, user.last_played_override.map(minute));
        draft.links.clone_from(&user.links);
        draft.status = user.completion_status;
        draft.hidden = user.hidden;
        draft
    }

    /// What the form would hold without any of the player's own values.
    pub fn store(game: &GameEntity) -> Draft {
        let (meta, played) = (&game.metadata, &game.playtime);
        let text = |field| match field {
            Field::Title => game.title.clone(),
            Field::SortTitle => meta.sort_title.clone().unwrap_or_default(),
            Field::Description => meta.description.clone().unwrap_or_default(),
            Field::Developers => joined(&meta.developers),
            Field::Publishers => joined(&meta.publishers),
            Field::Genres => joined(&meta.genres),
            Field::Tags => joined(&meta.tags),
            Field::Released => meta
                .released_on
                .map(|d| d.date_naive().to_string())
                .unwrap_or_default(),
            Field::Hours => hours(played.total_seconds()),
            Field::Plays => played.session_count().to_string(),
            Field::LastPlayed => played.last_played().map(minute).unwrap_or_default(),
        };
        Draft {
            texts: Field::ALL.map(text),
            ..Draft::default()
        }
    }
}

/// Names can hold commas ("FromSoftware, Inc."), so lists are written with semicolons.
fn joined(list: &[String]) -> String {
    list.join("; ")
}

/// Genres and tags may also be typed with commas, as long as there is no semicolon.
pub fn split_list(raw: &str, commas: bool) -> Vec<String> {
    let comma = commas && !raw.contains(';');
    raw.split(|c| c == ';' || c == '\n' || (comma && c == ','))
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(String::from)
        .collect()
}

fn hours(seconds: u64) -> String {
    let text = format!("{:.2}", seconds as f64 / 3600.0);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn minute(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

/// `2026-12-09` or `2026-12-09 21:30`, in the player's own time zone.
fn read_minute(text: &str) -> Option<DateTime<Utc>> {
    let naive = NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M")
        .ok()
        .or_else(|| {
            let day = NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()?;
            day.and_hms_opt(12, 0, 0)
        })?;
    let local = Local.from_local_datetime(&naive).earliest()?;
    Some(local.with_timezone(&Utc))
}

/// What to write, and which field stops it. `link` is the row of a bad link.
#[derive(Debug, PartialEq)]
pub enum Refused {
    Field(Field, &'static str),
    Link(usize, &'static str),
}

#[derive(Debug)]
pub struct Change {
    pub title: Option<String>,
    pub details: UserDetailsInput,
}

pub struct Edit<'a> {
    /// What the form held when it was filled.
    pub base: &'a Draft,
    pub now: &'a Draft,
    /// Fields the player put back to the store's value.
    pub follow: &'a BTreeSet<Field>,
}

fn list(
    edit: &Edit,
    store: &Draft,
    field: Field,
    commas: bool,
    held: Option<Vec<String>>,
) -> Option<Vec<String>> {
    if !edit.touched(field) {
        return held;
    }
    let text = edit.now.text(field);
    (text.trim() != store.text(field).trim()).then(|| split_list(text, commas))
}

impl Edit<'_> {
    pub fn touched(&self, field: Field) -> bool {
        self.follow.contains(&field) || self.base.text(field) != self.now.text(field)
    }

    /// The field's own value: `held` while untouched, `None` when blank or the store's.
    fn own<T>(
        &self,
        store: &Draft,
        field: Field,
        held: Option<T>,
        read: impl Fn(&str) -> Option<T>,
        problem: &'static str,
    ) -> Result<Option<T>, Refused> {
        if !self.touched(field) {
            return Ok(held);
        }
        let text = self.now.text(field).trim();
        if text.is_empty() || text == store.text(field).trim() {
            return Ok(None);
        }
        read(text).map(Some).ok_or(Refused::Field(field, problem))
    }

    /// The whole change over `game`, the newest record.
    pub fn over(&self, game: &GameEntity) -> Result<Change, Refused> {
        let store = Draft::store(game);
        let user = &game.user;
        let mut details = user_details_input(game);
        let title = if self.touched(Field::Title) {
            let title = check_title(self.now.text(Field::Title)).map_err(|_| {
                Refused::Field(
                    Field::Title,
                    "A title is needed, of at most 512 characters.",
                )
            })?;
            Some(title).filter(|t| *t != game.title)
        } else {
            None
        };
        let words = |t: &str| Some(t.to_string());
        details.sort_title =
            self.own(&store, Field::SortTitle, user.sort_title.clone(), words, "")?;
        details.description = self.own(
            &store,
            Field::Description,
            user.description.clone(),
            words,
            "",
        )?;
        details.released_on = self.own(
            &store,
            Field::Released,
            user.released_on,
            |t| NaiveDate::parse_from_str(t, "%Y-%m-%d").ok(),
            "Write the date as year-month-day, like 2024-05-16.",
        )?;
        details.playtime_seconds_override = self.own(
            &store,
            Field::Hours,
            user.playtime_seconds_override,
            |t| {
                let hours: f64 = t.replace(',', ".").parse().ok()?;
                let fits = (0.0..=876_000.0).contains(&hours);
                fits.then(|| (hours * 3600.0).round() as u64)
            },
            "Write the hours as a number, like 12.5.",
        )?;
        details.play_count_override = self.own(
            &store,
            Field::Plays,
            user.play_count_override,
            |t| t.parse().ok().filter(|n| *n <= 1_000_000),
            "Write how many times as a whole number, up to a million.",
        )?;
        details.last_played_override = self.own(
            &store,
            Field::LastPlayed,
            user.last_played_override,
            |t| read_minute(t).filter(|at| *at <= Utc::now()),
            "Write a past day as 2024-05-16, or with a time as 2024-05-16 21:30.",
        )?;
        details.developers = list(self, &store, Field::Developers, false, details.developers);
        details.publishers = list(self, &store, Field::Publishers, false, details.publishers);
        details.genres = list(self, &store, Field::Genres, true, details.genres);
        details.tags = list(self, &store, Field::Tags, true, details.tags);
        if self.base.links != self.now.links {
            details.links = links(&self.now.links)?;
        }
        if self.base.status != self.now.status {
            details.completion_status = self.now.status;
        }
        if self.base.hidden != self.now.hidden {
            details.hidden = self.now.hidden;
        }
        Ok(Change { title, details })
    }
}

/// Rows left empty are dropped; a row half filled in stops the save.
fn links(rows: &[GameLink]) -> Result<Vec<GameLink>, Refused> {
    let mut kept = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let (label, url) = (row.label.trim(), row.url.trim());
        if label.is_empty() && url.is_empty() {
            continue;
        }
        if label.is_empty() || url.is_empty() {
            return Err(Refused::Link(i, "A link needs both a name and an address."));
        }
        let lower = url.to_ascii_lowercase();
        let known = ["https://", "http://", "file://"];
        if !known.iter().any(|k| lower.starts_with(k)) {
            let why = "An address starts with https://, http:// or file://.";
            return Err(Refused::Link(i, why));
        }
        kept.push(GameLink {
            label: label.into(),
            url: url.into(),
        });
    }
    Ok(kept)
}

#[cfg(test)]
#[path = "draft_tests.rs"]
mod tests;
