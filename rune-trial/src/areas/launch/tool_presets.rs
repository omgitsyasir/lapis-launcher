//! Ready-made and own settings for processor tools.

use rune::{El, col, row};

use super::{shared::*, tool_form, tools};
use crate::icons;
use crate::logic::processor_presets::*;
use crate::state::State;
use crate::views::controls::*;

const NAME: &str = "launch.preset.name";

/// Adds the variant of Steamless with these flags.
fn add_flags(s: &mut State, flags: SteamlessFlags) {
    tools::change(
        s,
        (
            "Steamless variant ready",
            "Choose it in a game's Launch tab.",
        ),
        move |settings| match apply_flag_preset(settings, flags) {
            FlagPresetResult::ToolId(_) => Ok(()),
            FlagPresetResult::NoBaseTool => {
                Err("Get Steamless first, with the button above.".into())
            }
            FlagPresetResult::Failed(why) => Err(why),
        },
        |_| {},
    );
}

fn steamless(s: &State) -> El {
    let tools = s.areas.launch.tools.ready();
    if !tools.is_some_and(|t| t.iter().any(is_steamless_tool)) {
        return note("Variants of Steamless appear here once it is set up.");
    }
    let every = SteamlessFlags {
        keep_bind: true,
        realign: true,
        recalc_checksum: true,
        keep_stub: true,
    };
    let one = SteamlessFlag::ALL.map(|flag| {
        let mut flags = SteamlessFlags::default();
        flag.set(&mut flags, true);
        (format!("{} ({})", flag.label(), flag.cli()), flags)
    });
    let all = one.into_iter().chain([("All four".to_string(), every)]);
    let chips = all.map(|(name, flags)| {
        button(&format!("variant-{}", flags.suffix()), &icons::ADD, &name)
            .on_press(move |s: &mut State| add_flags(s, flags))
    });
    col()
        .w_full()
        .gap(8.0)
        .child(note("Add a Steamless variant"))
        .child(buttons(chips))
}

fn save(s: &mut State) {
    let Some(name) = s.form.filled(NAME) else {
        return s.toast_bad("The preset was not saved", "Give it a name first.");
    };
    let preset = match tool_form::preset(s, name.clone()) {
        Ok(preset) => preset,
        Err(why) => return s.toast_bad("The preset was not saved", why),
    };
    if upsert_custom_preset(&mut s.ui.processor_presets, preset) {
        s.save_ui();
        s.form.set(NAME, "");
        s.toast("Preset saved", name);
    } else {
        s.toast_bad(
            "The preset was not saved",
            format!("There can be {MAX_CUSTOM_PRESETS} at most. Remove one first."),
        );
    }
}

fn own(s: &State) -> El {
    let mut list = col().w_full().gap(8.0);
    for preset in &s.ui.processor_presets {
        let (used, gone) = (preset.clone(), preset.name.clone());
        let end = row()
            .gap(6.0)
            .child(
                button(&format!("preset-use-{}", preset.name), &icons::EDIT, "Use").on_press(
                    move |s: &mut State| {
                        s.form.set(tool_form::NAME, used.name.clone());
                        tool_form::fill(s, &used.args, &used.output_pattern, used.timeout_sec);
                    },
                ),
            )
            .child(
                button(&format!("preset-gone-{gone}"), &icons::TRASH, "")
                    .label(format!("Remove {gone}"))
                    .on_press(move |s: &mut State| {
                        remove_custom_preset(&mut s.ui.processor_presets, &gone);
                        s.save_ui();
                        s.toast("Preset removed", gone.clone());
                    }),
            );
        let detail = format!(
            "{}  →  {}  ·  at most {} s",
            preset.args, preset.output_pattern, preset.timeout_sec
        );
        let key = format!("preset-{}", preset.name);
        list = list.child(entry(key, heading(&preset.name, []), detail, end));
    }
    list
}

pub fn card(s: &State) -> El {
    folding(s, "launch.presets", "Presets", || {
        let templates = BUILTIN_TEMPLATES.iter().map(|t| {
            button(&format!("template-{}", t.name), &icons::EDIT, t.name)
                .on_press(|s: &mut State| tool_form::fill(s, t.args, t.output_pattern, 120))
        });
        let keep = row()
            .w_full()
            .gap(8.0)
            .child(col().grow(1.0).shrink().child(field_enter(
                s,
                NAME,
                "Name of the preset",
                |s, _| save(s),
            )))
            .child(
                button("preset-save", &icons::SAVE, "Save")
                    .h(38.0)
                    .on_press(save),
            );
        col()
            .w_full()
            .gap(14.0)
            .child(steamless(s))
            .child(note("Fill the form above with"))
            .child(buttons(templates))
            .child(own(s))
            .child(labelled(
                "Keep the form as a preset",
                "Arguments, result file and time limit are kept, not the program.",
                keep,
            ))
    })
}
