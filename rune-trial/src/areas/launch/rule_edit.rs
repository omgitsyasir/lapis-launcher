//! The dialog that adds or changes one rule.

use std::path::Path;

use lapis_domain::Os;
use rune::{El, FileDialogOptions, Tx, col, row};

use super::rules::{self, Rule, os_name};
use super::{shared::*, tested};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const PATH: &str = "launch.rule.path";
const INCLUDE: &str = "launch.rule.include";
const TEST: &str = "rule-draft";

#[derive(Default)]
pub struct Draft {
    old: Option<Rule>,
    /// Carries what the form does not show, such as the store a rule belongs to.
    rule: Option<Rule>,
    problem: Option<String>,
}

pub fn open(s: &mut State, old: Option<Rule>, from: &Rule) {
    s.form.set(PATH, from.path());
    if let Rule::Save(rule) = from {
        s.form.set(INCLUDE, rule.include.join(", "));
    }
    s.areas.launch.game.tested.remove(TEST);
    s.areas.launch.rule = Draft {
        old,
        rule: Some(from.clone()),
        problem: None,
    };
    s.show(dialog);
}

/// The rule as the form has it now.
fn read(s: &State) -> Result<Rule, String> {
    let path = s.form.filled(PATH).ok_or("Say where the files are.")?;
    let rule = s.areas.launch.rule.rule.clone();
    match rule.ok_or("Open the rule again.")? {
        Rule::Save(mut rule) => {
            rule.path = path;
            let include = s.form.get(INCLUDE).split(',').map(str::trim);
            rule.include = include
                .filter(|p| !p.is_empty())
                .map(str::to_owned)
                .collect();
            if !rule.include_is_valid() {
                return Err(
                    "“Only these files” takes names such as *.sav, without folders.".into(),
                );
            }
            Ok(Rule::Save(rule))
        }
        Rule::Config(mut rule) => {
            rule.path = path;
            Ok(Rule::Config(rule))
        }
        Rule::Achievement(mut rule) => {
            rule.path = path;
            if rule.format.is_empty() {
                return Err("Choose the format of the file.".into());
            }
            Ok(Rule::Achievement(rule))
        }
    }
}

/// Runs `then` with the rule, or shows what is missing.
fn with(s: &mut State, then: impl FnOnce(&mut State, Rule)) {
    match read(s) {
        Ok(rule) => {
            s.areas.launch.rule.problem = None;
            then(s, rule);
        }
        Err(why) => s.areas.launch.rule.problem = Some(why),
    }
}

fn save(s: &mut State) {
    with(s, |s, rule| {
        let old = s.areas.launch.rule.old.clone();
        rules::save(s, old, Some(rule), |s| {
            s.close_dialog();
            s.toast("Rule saved", "It counts from the next save on.");
        });
    });
}

/// A path as other PCs can use it too: the known folders by name.
pub fn portable(
    path: &Path,
    install: Option<&Path>,
    var: impl Fn(&str) -> Option<String>,
) -> String {
    let named = ["LOCALAPPDATA", "APPDATA", "USERPROFILE"];
    let named = named
        .iter()
        .filter_map(|n| Some((format!("%{n}%"), var(n)?.into())));
    let install = install.map(|dir| ("{InstallDir}".to_string(), dir.to_path_buf()));
    for (name, folder) in install.into_iter().chain(named) {
        if let Ok(rest) = path.strip_prefix(&folder) {
            let rest = rest.to_string_lossy().replace('\\', "/");
            return format!("{name}/{rest}").trim_end_matches('/').into();
        }
    }
    path.to_string_lossy().replace('\\', "/")
}

fn browse(s: &mut State, tx: &mut Tx) {
    let id = s.areas.launch.game.id.map(|id| id.to_string());
    let install = id.and_then(|id| s.entities.get(&id)?.install_dir.clone());
    let options = FileDialogOptions {
        title: "Choose the folder".into(),
        directory: install.clone(),
        ..FileDialogOptions::default()
    };
    tx.open_folder(options, move |s: &mut State, picked, _| {
        if let Ok(Some(path)) = picked {
            let var = |name: &str| std::env::var(name).ok();
            s.form.set(PATH, portable(&path, install.as_deref(), var));
        }
    });
}

fn change(s: &mut State, change: impl FnOnce(&mut Rule)) {
    if let Some(rule) = &mut s.areas.launch.rule.rule {
        change(rule);
    }
}

fn save_part(s: &State, rule: &lapis_domain::SavePathRule) -> El {
    let mut systems = row().flex_wrap().gap(6.0);
    for os in [Os::Windows, Os::Linux, Os::Macos] {
        let on = rule.os.contains(&os);
        let name = os_name(os);
        systems = systems.child(chip(&format!("rule-{name}"), name, on).on_press(
            move |s: &mut State| {
                change(s, |rule| {
                    if let Rule::Save(rule) = rule {
                        if on {
                            rule.os.retain(|o| *o != os);
                        } else {
                            rule.os.push(os);
                        }
                    }
                });
            },
        ));
    }
    col()
        .w_full()
        .gap(14.0)
        .child(labelled(
            "Only these files",
            "Names with * and ?, separated by commas. Leave empty for the whole folder.",
            field(s, INCLUDE, "*.sav, profile*.dat"),
        ))
        .child(toggle(
            "rule-deep",
            "Also in subfolders",
            "",
            rule.recursive,
            |s| {
                change(s, |rule| {
                    if let Rule::Save(rule) = rule {
                        rule.recursive ^= true;
                    }
                });
            },
        ))
        .child(labelled(
            "For the game's version for",
            "None chosen means all of them.",
            systems,
        ))
}

fn format_part(s: &State, now: &str) -> El {
    let formats = &s.areas.launch.game.formats;
    formats.view("Reading the formats…", |formats| {
        let options: Vec<(String, String)> = formats
            .iter()
            .map(|f| (f.id.clone(), f.display_name.clone()))
            .collect();
        let usual = formats.iter().find(|f| f.id == now);
        let usual = usual.map(|f| f.default_paths.join("\n"));
        let mut help = "What kind of file it is.".to_string();
        if let Some(paths) = usual.filter(|p| !p.is_empty()) {
            help = format!("Usually at:\n{paths}");
        }
        let list = dropdown(s, "launch.rule.format", &options, now, |s, picked| {
            let formats = s.areas.launch.game.formats.ready();
            let usual = formats.and_then(|f| f.iter().find(|f| f.id == picked));
            let usual = usual.and_then(|f| f.default_paths.first().cloned());
            if let (None, Some(path)) = (s.form.filled(PATH), usual) {
                s.form.set(PATH, path);
            }
            change(s, |rule| {
                if let Rule::Achievement(rule) = rule {
                    rule.format = picked.into();
                }
            });
        });
        labelled("Format", &help, list)
    })
}

fn dialog(s: &State) -> El {
    let draft = &s.areas.launch.rule;
    let Some(rule) = &draft.rule else {
        return col();
    };
    let place = row()
        .w_full()
        .gap(8.0)
        .child(el_grow(field(
            s,
            PATH,
            "%APPDATA%/Game or {InstallDir}/Saves",
        )))
        .child(
            button("rule-browse", &icons::FOLDER, "Browse")
                .h(38.0)
                .on_press(browse),
        );
    let mut body = col().w_full().gap(14.0).child(labelled(
        if matches!(rule, Rule::Save(_)) {
            "Folder or file"
        } else {
            "File"
        },
        "Understands {InstallDir}, {StoreUserId}, %APPDATA% and the like; * stands for any name.",
        place,
    ));
    body = match rule {
        Rule::Save(rule) => body.child(save_part(s, rule)),
        Rule::Config(rule) => body.child(toggle(
            "rule-snapshot",
            "Keep with the saves",
            "Every saved state then holds these settings too.",
            rule.snapshot,
            |s| {
                change(s, |rule| {
                    if let Rule::Config(rule) = rule {
                        rule.snapshot ^= true;
                    }
                });
            },
        )),
        Rule::Achievement(rule) => body.child(format_part(s, &rule.format)),
    };
    if let Some(found) = tested::view(s, TEST) {
        body = body.child(found);
    }
    if let Some(why) = &draft.problem {
        body = body.child(warning(red(), why));
    }
    let title = match (&draft.old, rule) {
        (Some(_), _) => "Edit rule",
        (None, Rule::Save(_)) => "Add a place for saves",
        (None, Rule::Config(_)) => "Add a settings file",
        (None, Rule::Achievement(_)) => "Add an achievement file",
    };
    let saving = busy(s, "rules");
    let end = row()
        .gap(10.0)
        .child(
            button("rule-no", &icons::CLOSE, "Cancel")
                .h(38.0)
                .on_press(|s: &mut State| s.close_dialog()),
        )
        .child(
            button("rule-test", &icons::SEARCH, "Test")
                .h(38.0)
                .on_press(|s: &mut State| {
                    with(s, |s, rule| tested::start(s, TEST.into(), rule));
                }),
        )
        .child(primary("rule-yes", if saving { "Saving…" } else { "Save" }).on_press(save));
    dialog_card(title, 600.0, body, end)
}

fn el_grow(inner: El) -> El {
    col().grow(1.0).shrink().child(inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picked_folder_works_on_other_pcs() {
        let var = |name: &str| {
            let home = "/home/me".to_string();
            match name {
                "APPDATA" => Some(format!("{home}/Roaming")),
                "USERPROFILE" => Some(home),
                _ => None,
            }
        };
        let install = Path::new("/games/One");
        let on = |path: &str| portable(Path::new(path), Some(install), var);
        assert_eq!(on("/games/One/Saves"), "{InstallDir}/Saves");
        assert_eq!(on("/games/One"), "{InstallDir}");
        assert_eq!(on("/home/me/Roaming/One"), "%APPDATA%/One");
        assert_eq!(on("/home/me/Documents"), "%USERPROFILE%/Documents");
        assert_eq!(on("/else/x"), "/else/x");
    }
}
