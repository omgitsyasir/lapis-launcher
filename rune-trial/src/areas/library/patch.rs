//! Running Steamless over the chosen games. The game's own program is never changed: the
//! result is kept apart and used when the game starts.

use lapis_domain::ProcessorStatus;
use lapis_engine::GameProcessorConfig;
use rune::{El, col, row, text};
use uuid::Uuid;

use super::bulk;
use super::details::games;
use crate::icons;
use crate::logic::processor_presets::{
    FlagPresetResult, SteamlessFlag, SteamlessFlags, apply_flag_preset,
};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, chip, dialog_card, note, primary};

#[derive(Default)]
pub struct Patch {
    flags: SteamlessFlags,
    pub busy: bool,
    pub report: Option<Report>,
    pub error: Option<String>,
    targets: Vec<String>,
}

#[derive(Default, Debug)]
pub struct Report {
    pub applied: usize,
    pub not_needed: usize,
    pub failed: Vec<String>,
    pub skipped: Vec<String>,
}

impl Report {
    fn summary(&self) -> String {
        format!(
            "{} done, {} needed nothing, {} failed, {} left out",
            self.applied,
            self.not_needed,
            self.failed.len(),
            self.skipped.len()
        )
    }
}

/// Opens the dialog for some games.
pub fn open(s: &mut State, targets: Vec<String>) {
    let patch = &mut s.areas.library.patch;
    if !patch.busy {
        patch.report = None;
        patch.error = None;
        patch.targets = targets;
    }
    s.show(view);
}

pub fn run(s: &mut State) {
    let patch = &mut s.areas.library.patch;
    if patch.busy {
        return;
    }
    let ids: Vec<Uuid> = patch
        .targets
        .iter()
        .filter_map(|t| t.parse().ok())
        .collect();
    if ids.is_empty() {
        patch.error = Some("Choose one or more games in the library first.".into());
        return;
    }
    patch.busy = true;
    patch.report = None;
    patch.error = None;
    let flags = patch.flags;
    s.ask(
        move |backend| async move {
            let mut settings = backend.processor_settings().await?;
            let refuse = |why: String| lapis_launcher_core::engine_error("processor.invalid", why);
            let tool = match apply_flag_preset(&mut settings, flags) {
                FlagPresetResult::ToolId(id) => id,
                FlagPresetResult::NoBaseTool => {
                    return Err(refuse(
                        "Steamless is not set up. Add it in Settings, under Launching, first."
                            .into(),
                    ));
                }
                FlagPresetResult::Failed(why) => return Err(refuse(why)),
            };
            if !flags.is_empty() {
                backend.set_processor_settings(settings).await?;
            }
            let mut report = Report::default();
            for id in ids {
                let Some(game) = backend.get_game(id).await? else {
                    continue;
                };
                if !game.state.has_files() {
                    report
                        .skipped
                        .push(format!("{}: not installed here", game.title));
                    continue;
                }
                let config = GameProcessorConfig {
                    enabled: true,
                    tool_id: Some(tool.clone()),
                    exe: game.processor.exe.clone(),
                };
                let record = match backend.set_game_processor(id, config).await {
                    Ok(_) => backend.rerun_processor(id).await,
                    Err(error) => Err(error),
                };
                match record {
                    Ok(record) => match record.status {
                        ProcessorStatus::Applied => report.applied += 1,
                        ProcessorStatus::NotNeeded => report.not_needed += 1,
                        ProcessorStatus::Failed => {
                            let why = record.message.unwrap_or_else(|| "no reason given".into());
                            report.failed.push(format!("{}: {why}", game.title));
                        }
                        other => report.skipped.push(format!("{}: {other:?}", game.title)),
                    },
                    Err(error) => report
                        .failed
                        .push(format!("{}: {}", game.title, error.message)),
                }
            }
            Ok(report)
        },
        |s, answer| {
            let patch = &mut s.areas.library.patch;
            patch.busy = false;
            match answer {
                Ok(report) => {
                    let (summary, bad) = (report.summary(), !report.failed.is_empty());
                    patch.report = Some(report);
                    if bad {
                        s.toast_bad("Steamless finished with problems", summary);
                    } else {
                        s.toast("Steamless finished", summary);
                    }
                }
                Err(why) => {
                    patch.error = Some(why.clone());
                    s.toast_bad("Steamless did not run", why);
                }
            }
        },
    );
}

/// Opens the dialog for the chosen games.
pub fn open_chosen(s: &mut State) {
    let chosen = bulk::chosen(s);
    open(s, chosen);
}

fn view(s: &State) -> El {
    let patch = &s.areas.library.patch;
    let mut flags = row().w_full().flex_wrap().gap(6.0);
    for flag in SteamlessFlag::ALL {
        let on = flag.is_set(&patch.flags);
        flags = flags.child(
            chip(&format!("patch-{}", flag.slug()), flag.label(), on).on_press(
                move |s: &mut State| {
                    let patch = &mut s.areas.library.patch;
                    if !patch.busy {
                        patch.flags.toggle(flag);
                    }
                },
            ),
        );
    }
    let mut body = col()
        .w_full()
        .gap(14.0)
        .child(note(format!(
            "Runs on {}. The programs in the game folders stay as they are: the result is kept \
             apart and used when a game starts.",
            games(patch.targets.len())
        )))
        .child(text("Options").font(STRONG).color(ink()))
        .child(flags);
    if patch.busy {
        body = body.child(note(
            "Working… you may close this; a notice tells when it is done.",
        ));
    }
    if let Some(error) = &patch.error {
        body = body.child(text(error.clone()).font(BODY).color(red()).wrap());
    }
    if let Some(report) = &patch.report {
        let mut lines = col()
            .key("patch-report")
            .w_full()
            .gap(5.0)
            .child(text(report.summary()).font(STRONG).color(ink()).wrap());
        for (list, tint) in [(&report.failed, red()), (&report.skipped, amber())] {
            for line in list {
                lines = lines.child(text(line.clone()).font(LABEL).color(tint).wrap());
            }
        }
        body = body.child(
            col()
                .w_full()
                .max_h(220.0)
                .scroll(rune::ScrollSpec::default())
                .child(lines),
        );
    }
    let run_button = primary(
        "patch-run",
        if patch.busy {
            "Running…"
        } else {
            "Run Steamless"
        },
    );
    let run_button = if patch.busy {
        run_button.opacity(0.6)
    } else {
        run_button.on_press(run)
    };
    let buttons = row()
        .gap(10.0)
        .child(
            button("patch-close", &icons::CLOSE, "Close")
                .h(38.0)
                .on_press(|s: &mut State| s.close_dialog()),
        )
        .child(run_button);
    dialog_card("Steamless", 560.0, body, buttons)
}
