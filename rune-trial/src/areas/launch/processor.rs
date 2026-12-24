//! The tool that changes a copy of a game's executable before it starts.

use lapis_domain::{ProcessorStatus, ProcessorTool, default_processor_exe};
use lapis_engine::GameEntity;
use rune::{Color, El, col, row};

use super::processor_work::*;
use super::shared::*;
use crate::areas::Section;
use crate::icons;
use crate::logic::processor_presets::*;
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::controls::{button, chip, fact, note};

pub fn status(status: ProcessorStatus) -> (&'static str, Color) {
    match status {
        ProcessorStatus::Applied => ("Applied", green()),
        ProcessorStatus::NotNeeded => ("Nothing to change", blue()),
        ProcessorStatus::Failed => ("Failed", red()),
        ProcessorStatus::Pending => ("At the next start", amber()),
        ProcessorStatus::Off => ("Off", muted()),
    }
}

fn choices(tools: &[ProcessorTool], game: &GameEntity) -> El {
    let now = game.processor.tool_id.as_deref();
    let now = now.filter(|_| game.processor.enabled);
    let mut chips = row().w_full().flex_wrap().gap(6.0).child(
        chip("processor-off", "Off", now.is_none()).on_press(|s: &mut State| choose(s, None)),
    );
    for tool in tools {
        let id = tool.id.clone();
        let on = now == Some(tool.id.as_str());
        chips = chips.child(
            chip(&format!("processor-{id}"), &tool.name, on)
                .on_press(move |s: &mut State| choose(s, Some(id.clone()))),
        );
    }
    chips
}

fn flags(tool: &ProcessorTool) -> El {
    let set = flags_of_tool(tool);
    let mut chips = row().w_full().flex_wrap().gap(6.0);
    for flag in SteamlessFlag::ALL {
        chips = chips.child(chip(flag.cli(), flag.label(), flag.is_set(&set)).on_press(
            move |s: &mut State| {
                toggle_flag(s, flag);
            },
        ));
    }
    col()
        .w_full()
        .gap(6.0)
        .child(note("Steamless options for this game"))
        .child(chips)
}

/// Where the engine keeps the processed copy.
fn cache(game: &GameEntity) -> Option<std::path::PathBuf> {
    let record = game.processor.record.as_ref()?;
    match &record.output_path {
        Some(path) => path.parent().map(Into::into),
        None => {
            let dir = crate::extensions::data_dir()?.join("exe-cache");
            Some(dir.join(&record.source_sha256).join(&record.tool_id))
        }
    }
}

fn diagnostics(game: &GameEntity, tool: Option<&ProcessorTool>) -> El {
    let exe = game
        .processor
        .exe
        .clone()
        .or_else(|| default_processor_exe(game));
    let exe = exe.unwrap_or_else(|| "The game's own".into());
    let mut body = col().w_full().gap(2.0).child(fact("Works on", exe));
    if let Some(tool) = tool {
        let args = if tool.args.is_empty() {
            "none"
        } else {
            &tool.args
        };
        body = body
            .child(fact("Program", tool.path.clone()))
            .child(fact("Arguments", args))
            .child(fact("Result", tool.output_pattern.clone()))
            .child(fact("Gives up after", format!("{} s", tool.timeout_sec)));
    }
    if let Some(record) = &game.processor.record {
        let sha: String = record.source_sha256.chars().take(12).collect();
        body = body
            .child(fact("Last run", moment(record.ran_at)))
            .child(fact("Outcome", status(record.status).0))
            .child(fact("Original file", format!("{sha}…")));
        if let Some(path) = &record.output_path {
            body = body.child(fact("Processed copy", path.display().to_string()));
        }
        if let Some(words) = &record.message {
            body = body.child(note(words.clone()));
        }
    }
    let mut tools =
        vec![button("processor-exe", &icons::FOLDER, "Choose another executable").on_press(browse)];
    if game.processor.exe.is_some() {
        tools.push(
            button("processor-exe-usual", &icons::REFRESH, "Use the usual one")
                .on_press(|s: &mut State| set_exe(s, None)),
        );
    }
    if let Some(folder) = cache(game) {
        tools.push(
            button(
                "processor-cache",
                &icons::EXTERNAL,
                "Open the copy's folder",
            )
            .on_press(move |_: &mut State| crate::system::open_folder(&folder)),
        );
    }
    body.child(buttons(tools))
}

pub fn card(s: &State, index: usize) -> El {
    let Some(game) = s.entity(index) else {
        return col();
    };
    let working = s.areas.launch.processing.contains(&game.id);
    let (name, tint) = if working {
        ("Working…", blue())
    } else {
        status(game.processor.status)
    };
    let card =
        super::shared::card(&icons::CPU, "Executable processor", badge(name, tint)).child(note(
            "Runs a tool such as Steamless on a copy of the game's executable before it starts. \
             The original file is never changed.",
        ));
    let settings =
        button("processor-settings", &icons::SETTINGS, "Set up tools").on_press(|s: &mut State| {
            s.section = Section::Launching;
            s.visit(Page::Settings);
        });
    card.child(s.areas.launch.tools.view("Reading the tools…", |tools| {
        if tools.is_empty() {
            return col()
                .w_full()
                .gap(10.0)
                .child(note("No tool is set up yet."))
                .child(buttons([settings]));
        }
        let now = game.processor.tool_id.as_deref();
        let tool = tools.iter().find(|t| Some(t.id.as_str()) == now);
        let mut body = col().w_full().gap(12.0).child(choices(tools, game));
        if game.processor.enabled && tool.is_none() {
            body = body.child(warning(
                amber(),
                "The chosen tool is no longer set up. Choose another one or turn this off.",
            ));
        }
        if let Some(tool) = tool.filter(|t| game.processor.enabled && is_steamless_tool(t)) {
            body = body.child(flags(tool));
        }
        let mut list = Vec::new();
        if game.processor.enabled {
            let run = work_button(s, "processor-run", &icons::PLAY, "Run now", run_now);
            list.push(run);
        }
        if game.processor.record.is_some() {
            let clear = work_button(s, "processor-clear", &icons::TRASH, "Remove copy", clear);
            list.push(clear);
        }
        list.push(settings);
        body.child(buttons(list))
            .child(details(s, "launch.processor", "Details", || {
                diagnostics(game, tool)
            }))
    }))
}
