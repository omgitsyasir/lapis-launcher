//! How the install dialog looks, step by step.

use rune::{El, col, el, icon, row, spacer, text};

use super::wizard::{self, BRANCH, BUILD, FOLDER, Step, Wizard};
use super::{act, bytes, trouble};
use crate::icons;
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::controls::*;

const WIDTH: f32 = 600.0;

pub fn dialog(s: &State) -> El {
    let Some(wizard) = &s.areas.get.wizard else {
        return el();
    };
    let verb = if wizard.updates() {
        "Update"
    } else {
        "Install"
    };
    let title = format!("{verb} {}", wizard.game.title);
    if wizard.servers.is_empty() {
        return dialog_card(&title, 520.0, elsewhere(wizard), elsewhere_buttons(wizard));
    }
    let mut body = col().w_full().gap(16.0).child(steps(wizard.step));
    body = body.child(match wizard.step {
        Step::Source => sources(wizard),
        Step::Folder => folder(s, wizard),
        Step::Options => version(s, wizard),
        Step::Confirm => confirm(s, wizard),
    });
    if let Some(error) = &wizard.error {
        body = body.child(trouble(format!(
            "It did not start: {error} Nothing was changed."
        )));
    }
    dialog_card(&title, WIDTH, body, buttons(wizard))
}

/// Which step this is. Only a picture: the buttons below move.
fn steps(now: Step) -> El {
    let mut line = row().w_full().gap(8.0);
    for (step, name) in Step::ALL {
        let reached = step.place() <= now.place();
        line = line.child(
            col()
                .grow(1.0)
                .gap(6.0)
                .child(
                    el().w_full()
                        .h(3.0)
                        .radius(1.5)
                        .fill(if reached { blue() } else { edge() }),
                )
                .child(
                    text(name)
                        .font(LABEL)
                        .color(if step == now { ink() } else { muted() }),
                ),
        );
    }
    line
}

fn sources(wizard: &Wizard) -> El {
    let mut list = col().w_full().gap(8.0);
    for (index, source) in wizard.servers.iter().enumerate() {
        let on = index == wizard.chosen;
        let name = source.label.clone().unwrap_or(source.driver_key.clone());
        list = list.child(
            row()
                .key(format!("wizard-source-{index}"))
                .role("radio")
                .label(name.clone())
                .focusable(true)
                .w_full()
                .padding(14.0)
                .gap(12.0)
                .radius(11.0)
                .center_y()
                .fill(if on { blue().alpha(0.1) } else { surface() })
                .border(1.0, if on { blue().alpha(0.55) } else { edge() })
                .hover(veil(0.04))
                .on_press(move |s: &mut State| wizard::choose(s, index))
                .child(icon(&icons::SERVER, 18.0).color(if on { blue() } else { muted() }))
                .child(text(name).font(STRONG).color(ink()).truncate())
                .child(spacer())
                .child(text("Lapis server").font(LABEL).color(muted())),
        );
    }
    list.child(note(
        "Lapis installs from your own servers. Steam games that are not on one of them are \
         handed to Steam.",
    ))
}

fn folder(s: &State, wizard: &Wizard) -> El {
    let space = wizard.space.as_ref();
    if wizard.updates() {
        return col()
            .w_full()
            .gap(10.0)
            .child(fact("Folder", s.form.get(FOLDER)))
            .child(note(
                "The new files take the place of the old ones there. The old ones are kept \
                 beside it until the update is complete, and come back if it fails.",
            ));
    }
    let line = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            el().grow(1.0)
                .shrink()
                .child(field_enter(s, FOLDER, "Folder", |s, _| {
                    wizard::check(s, None)
                })),
        )
        .child(
            button("wizard-browse", &icons::FOLDER, "Browse…")
                .on_press(|s: &mut State, tx: &mut rune::Tx| wizard::browse(s, tx)),
        );
    let mut body = col().w_full().gap(10.0).child(labelled(
        "Install into",
        "The folder is made if it is not there yet.",
        line,
    ));
    let typed = s.form.get(FOLDER).trim();
    // What was found belongs to the folder it was found for.
    if let Some(space) = space.filter(|at| at.folder.as_os_str() == typed) {
        let free = space.free.map_or("Unknown".into(), bytes);
        body = body.child(fact("Free on this drive", free));
        if let Some(size) = wizard.game.install_size_bytes {
            body = body.child(fact("The game takes about", bytes(size)));
        }
        if let Some(why) = wizard.blocked() {
            body = body.child(trouble(why));
            if space.occupied && space.refused.is_none() {
                body = body.child(
                    button(
                        "wizard-subfolder",
                        &icons::ADD,
                        "Use a new folder inside it",
                    )
                    .on_press(|s: &mut State| wizard::subfolder(s)),
                );
            }
        }
    }
    body
}

fn version(s: &State, wizard: &Wizard) -> El {
    let game = &wizard.game;
    let mut body = col().w_full().gap(14.0);
    if let Some(have) = game.version.as_ref().and_then(|v| v.build_id.clone()) {
        body = body.child(fact("Installed build", have));
    }
    if let Some(check) = &game.version_check {
        body = body.child(fact("Latest known build", check.latest_build_id.clone()));
    }
    body.child(
        row()
            .w_full()
            .gap(12.0)
            .child(half(labelled("Build", "", field(s, BUILD, "Newest"))))
            .child(half(labelled("Branch", "", field(s, BRANCH, "Default")))),
    )
    .child(note(
        "Leave these alone for the newest version. They are passed to the server, which \
         decides what it can send: many only keep one build.",
    ))
}

fn half(inner: El) -> El {
    el().w(10.0).grow(1.0).child(inner)
}

fn confirm(s: &State, wizard: &Wizard) -> El {
    let source = wizard.servers.get(wizard.chosen);
    let from = source.map(|s| s.label.clone().unwrap_or(s.driver_key.clone()));
    let mut body = col()
        .w_full()
        .gap(2.0)
        .child(fact("From", from.unwrap_or_default()))
        .child(fact("Into", s.form.get(FOLDER)))
        .child(fact(
            "Build",
            s.form.filled(BUILD).unwrap_or("Newest".into()),
        ));
    if let Some(size) = wizard.game.install_size_bytes {
        body = body.child(fact("Size", bytes(size)));
    }
    body.child(el().h(8.0)).child(note(if wizard.updates() {
        "Your saves are backed up first. If that fails, nothing is replaced."
    } else {
        "Files are gathered beside the folder and moved in once they are complete. \
         Cancelling never touches anything that was there before."
    }))
}

fn buttons(wizard: &Wizard) -> El {
    let mut line = row().gap(10.0);
    line = line.child(if wizard.step == Step::Source {
        button("wizard-close", &icons::CLOSE, "Not now")
            .h(38.0)
            .on_press(|s: &mut State| wizard::close(s))
    } else {
        act(
            button("wizard-back", &icons::BACK, "Back").h(38.0),
            !wizard.starting,
            wizard::back,
        )
    });
    let label = match wizard.step {
        _ if wizard.starting => "Starting…",
        _ if wizard.checking => "Checking…",
        Step::Confirm if wizard.updates() => "Back up saves and update",
        Step::Confirm => "Install",
        _ => "Next",
    };
    let ready = !wizard.starting && !wizard.checking;
    line.child(act(primary("wizard-next", label), ready, wizard::next))
}

/// No server has it: say so, and who can install it instead.
fn elsewhere(wizard: &Wizard) -> El {
    let words = if wizard.app().is_some() {
        "None of your Lapis servers has this game. Lapis installs from your own servers and \
         hands other Steam games to Steam, which installs what you own."
    } else {
        "None of your Lapis servers has this game. Add a server that does in Settings, or \
         point Lapis at a folder that already holds it."
    };
    text(words).font(BODY.lh(22.0)).color(muted()).wrap()
}

fn elsewhere_buttons(wizard: &Wizard) -> El {
    let mut line = row()
        .gap(10.0)
        .child(
            button("wizard-close", &icons::CLOSE, "Not now")
                .h(38.0)
                .on_press(|s: &mut State| wizard::close(s)),
        )
        .child(
            button("wizard-folder", &icons::FOLDER, "I have it in a folder")
                .h(38.0)
                .on_press(|s: &mut State| {
                    wizard::close(s);
                    super::add::by_folder(s);
                    s.visit(Page::Add);
                }),
        );
    if let Some(app) = wizard.app() {
        line = line.child(primary("wizard-steam", "Open in Steam").on_press(
            move |s: &mut State| {
                crate::system::steam_install(app);
                wizard::close(s);
                s.toast("Continue in Steam", "It installs the games you own");
            },
        ));
    } else {
        line = line.child(
            primary("wizard-servers", "Sync & servers").on_press(|s: &mut State| {
                wizard::close(s);
                s.section = crate::areas::Section::Sync;
                s.visit(Page::Settings);
            }),
        );
    }
    line
}
