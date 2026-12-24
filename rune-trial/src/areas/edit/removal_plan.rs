//! What an uninstall would delete and keep, in words and in full.

use std::path::Path;

use lapis_domain::{GameState, KeptReason, UninstallCategory, UninstallPlan};
use rune::{El, col, icon, row, spacer, text};

use super::size;
use crate::icons;
use crate::theme::*;
use crate::views::controls::{fact, note};

fn category(category: UninstallCategory) -> &'static str {
    match category {
        UninstallCategory::Files => "Game files",
        UninstallCategory::Saves => "Saves",
        UninstallCategory::ConfigProfiles => "Settings profiles",
        UninstallCategory::Caches => "Caches",
        UninstallCategory::Snapshots => "Save history",
        UninstallCategory::Media => "Pictures",
    }
}

fn reason(reason: KeptReason) -> &'static str {
    match reason {
        KeptReason::SharedFolder => "other things are in that folder too",
        KeptReason::Link => "it is a link to somewhere else",
        KeptReason::UnresolvedRule => "it names no folder on this computer",
        KeptReason::Missing => "it is not there",
        KeptReason::Changed => "it changed after this list was made",
    }
}

fn after(state: Option<GameState>) -> &'static str {
    match state {
        None => "Gone from the library",
        Some(GameState::Installed) => "Stays installed",
        Some(GameState::Available) => "In the library, ready to install again",
        Some(GameState::Broken) => "In the library, needing repair",
        Some(GameState::Staged) => "In the library, needing setup",
        Some(_) => "In the library, not installed",
    }
}

pub fn total(plan: &UninstallPlan) -> u64 {
    plan.items.iter().map(|i| i.bytes).sum()
}

/// Whether the plan would change anything at all.
pub fn does_something(plan: &UninstallPlan) -> bool {
    !plan.items.is_empty() || plan.remove_record
}

/// Bytes per kind, in the plan's order.
fn sums(plan: &UninstallPlan) -> Vec<(UninstallCategory, u64)> {
    let mut sums: Vec<(UninstallCategory, u64)> = Vec::new();
    for item in &plan.items {
        match sums.iter_mut().find(|(c, _)| *c == item.category) {
            Some((_, bytes)) => *bytes += item.bytes,
            None => sums.push((item.category, item.bytes)),
        }
    }
    sums
}

/// The question's words: every kind with its size, and what follows.
pub fn sentence(plan: &UninstallPlan) -> String {
    let mut words = String::new();
    if !plan.items.is_empty() {
        let kinds: Vec<String> = sums(plan)
            .into_iter()
            .map(|(kind, bytes)| format!("{} ({})", category(kind).to_lowercase(), size(bytes)))
            .collect();
        words = format!("This deletes from your disk: {}. ", kinds.join(", "));
        const NAMED: usize = 6;
        let named: Vec<String> = plan
            .items
            .iter()
            .take(NAMED)
            .map(|i| i.path.display().to_string())
            .collect();
        words += &format!("\n\n{}", named.join("\n"));
        if plan.items.len() > NAMED {
            words += &format!(
                "\nand {} more, all listed on the page",
                plan.items.len() - NAMED
            );
        }
        words += "\n\n";
    }
    if plan.safety_snapshot {
        words += "The saves are recorded in the save history first. ";
    }
    if plan.remove_record {
        words += "The game leaves your library, with its playtime and your own details. ";
    }
    words + "This cannot be undone."
}

fn line(glyph: &'static rune::Icon, path: &str, small: String, end: Option<String>) -> El {
    let mut line = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(icon(glyph, 15.0).color(muted()))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(4.0)
                .child(
                    text(path.to_string())
                        .font(BODY)
                        .color(ink())
                        .wrap_anywhere(),
                )
                .child(text(small).font(LABEL).color(muted()).wrap()),
        );
    if let Some(end) = end {
        line = line.child(text(end).font(LABEL).color(ink()));
    }
    line
}

/// The whole plan: nothing is left out or cut short.
pub fn view(plan: &UninstallPlan) -> El {
    let mut page = col().w_full().gap(14.0);
    if plan.items.is_empty() {
        page = page.child(note("Nothing on your disk is deleted."));
    } else {
        page = page.child(
            row()
                .w_full()
                .child(text("Deleted").font(STRONG).color(red()))
                .child(spacer())
                .child(text(size(total(plan))).font(STRONG).color(red())),
        );
    }
    for item in &plan.items {
        let what = if item.folder {
            "the whole folder"
        } else {
            "a file"
        };
        page = page.child(line(
            if item.folder {
                &icons::FOLDER
            } else {
                &icons::SAVE
            },
            &shown(&item.path),
            format!("{}, {what}", category(item.category)),
            Some(size(item.bytes)),
        ));
    }
    if !plan.kept.is_empty() {
        page = page.child(text("Kept, though you asked").font(STRONG).color(amber()));
    }
    for kept in &plan.kept {
        let why = format!("{}: {}", category(kept.category), reason(kept.reason));
        page = page.child(line(&icons::SHIELD, &kept.path, why, None));
    }
    if plan.safety_snapshot {
        page = page.child(fact("Before anything is deleted", "The saves are recorded"));
    }
    page.child(fact("Afterwards", after(plan.state_after)))
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}
