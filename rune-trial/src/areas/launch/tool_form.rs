//! Adding a processor tool by hand.

use lapis_domain::{MAX_PROCESSOR_TIMEOUT_SECONDS, MIN_PROCESSOR_TIMEOUT_SECONDS, ProcessorTool};
use rune::{El, FileDialogOptions, Tx, col, row};

use super::{shared::*, tools};
use crate::icons;
use crate::logic::processor_presets::ProcessorPreset;
use crate::state::State;
use crate::views::controls::*;

const ID: &str = "launch.tool.id";
pub const NAME: &str = "launch.tool.name";
const PATH: &str = "launch.tool.path";
const ARGS: &str = "launch.tool.args";
const OUTPUT: &str = "launch.tool.output";
const TIMEOUT: &str = "launch.tool.timeout";
const FIELDS: [&str; 6] = [ID, NAME, PATH, ARGS, OUTPUT, TIMEOUT];

/// The part of the form that does not name one program.
pub fn preset(s: &State, name: String) -> Result<ProcessorPreset, String> {
    let least = MIN_PROCESSOR_TIMEOUT_SECONDS;
    let most = MAX_PROCESSOR_TIMEOUT_SECONDS;
    let timeout_sec = match s.form.filled(TIMEOUT) {
        None => 120,
        Some(typed) => {
            let seconds = typed.parse().ok().filter(|t| (least..=most).contains(t));
            seconds.ok_or(format!("The time limit is {least} to {most} seconds."))?
        }
    };
    let args = s.form.get(ARGS).trim().to_string();
    lapis_domain::split_args(&args).map_err(|e| format!("The arguments: {e}"))?;
    Ok(ProcessorPreset {
        name,
        args,
        output_pattern: s.form.filled(OUTPUT).unwrap_or("{exeName}".into()),
        timeout_sec,
    })
}

pub fn fill(s: &mut State, args: &str, output: &str, timeout: u32) {
    s.form.set(ARGS, args);
    s.form.set(OUTPUT, output);
    s.form.set(TIMEOUT, timeout.to_string());
    s.form.unfolded.insert("launch.tool".into());
}

/// An id made from the name, when none is typed.
fn slug(name: &str) -> String {
    let words = name.split(|c: char| !c.is_ascii_alphanumeric());
    let words: Vec<_> = words.filter(|w| !w.is_empty()).collect();
    words.join("-").to_ascii_lowercase()
}

fn read(s: &State) -> Result<ProcessorTool, String> {
    let name = s.form.filled(NAME).ok_or("Give the tool a name.")?;
    let path = s.form.filled(PATH).ok_or("Choose the program.")?;
    let id = s.form.filled(ID).unwrap_or_else(|| slug(&name));
    let id = id.to_ascii_lowercase();
    if id.is_empty() {
        return Err("Type an ID for the tool, in plain letters and digits.".into());
    }
    let shape = preset(s, name)?;
    Ok(ProcessorTool {
        id,
        name: shape.name,
        path,
        args: shape.args,
        output_pattern: shape.output_pattern,
        timeout_sec: shape.timeout_sec,
    })
}

fn add(s: &mut State) {
    let tool = match read(s) {
        Ok(tool) => tool,
        Err(why) => return s.toast_bad("The tool was not added", why),
    };
    tools::change(
        s,
        ("Tool added", "Choose it in a game's Launch tab."),
        move |settings| {
            if settings.tools.iter().any(|t| t.id == tool.id) {
                return Err(format!(
                    "There is a tool with the ID “{}” already.",
                    tool.id
                ));
            }
            settings.tools.push(tool);
            Ok(())
        },
        |s| {
            for key in FIELDS {
                s.form.set(key, "");
            }
        },
    );
}

fn browse(_: &mut State, tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Choose the program".into(),
        add_to_recent: false,
        ..FileDialogOptions::default()
    };
    tx.open_file(options, |s: &mut State, picked, _| {
        if let Ok(Some(path)) = picked {
            s.form.set(PATH, path.to_string_lossy());
        }
    });
}

pub fn card(s: &State) -> El {
    folding(s, "launch.tool", "Add a tool of your own", || {
        let program = row()
            .w_full()
            .gap(8.0)
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .child(field(s, PATH, "C:\\Tools\\patcher.exe")),
            )
            .child(
                button("tool-browse", &icons::FOLDER, "Browse")
                    .h(38.0)
                    .on_press(browse),
            );
        let adding = if busy(s, "tools") {
            "Adding…"
        } else {
            "Add tool"
        };
        col()
            .w_full()
            .gap(14.0)
            .child(labelled("Name", "", field(s, NAME, "My patcher")))
            .child(labelled("Program", "A full path.", program))
            .child(labelled(
                "Arguments",
                "{input} is the copy to work on, {output} where the result goes, {dir} the work \
                 folder and {exeName} the file's name.",
                field(s, ARGS, "--quiet {input}"),
            ))
            .child(labelled(
                "Result file",
                "Its name inside the work folder.",
                field(s, OUTPUT, "{exeName}"),
            ))
            .child(labelled(
                "Give up after, in seconds",
                "",
                field(s, TIMEOUT, "120"),
            ))
            .child(labelled(
                "ID",
                "Made from the name when left empty.",
                field(s, ID, "my-patcher"),
            ))
            .child(row().child(primary("tool-add", adding).on_press(add)))
    })
}
