//! Installing an extension: from a zip, from a folder, or from a GitHub release. What it
//! may touch is shown first; it stays off until the player turns it on.

use std::path::PathBuf;

use lapis_engine::InstalledExtension;
use lapis_launcher_core::extension_install::InstallSourceDto;
use rune::{El, FileDialogOptions, Tx, col, el, row, text};

use super::package::{self, Manifest, Package};
use super::{Item, actions, card, dev, load};
use crate::areas::get::{act, trouble};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const REPO: &str = "get.ext.repo";
const TAG: &str = "get.ext.tag";

#[derive(Default)]
pub struct Install {
    /// The package being looked at.
    review: Option<(Package, Manifest)>,
    /// One that was just installed, and is still off.
    fresh: Option<Item>,
    pub busy: bool,
    error: Option<String>,
}

fn at(s: &mut State) -> &mut Install {
    &mut s.areas.get.ext.install
}

pub fn browse_zip(s: &mut State, tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Choose an extension".into(),
        ..Default::default()
    }
    .filter("Extensions", &["zip"]);
    let _ = s;
    tx.open_file(options, picked);
}

pub fn browse_folder(s: &mut State, tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Choose an extension's folder".into(),
        ..Default::default()
    };
    let _ = s;
    tx.open_folder(options, picked);
}

fn picked(s: &mut State, answer: rune::FileDialogResult, _: &mut Tx) {
    match answer {
        Ok(Some(path)) => review_path(s, path),
        Ok(None) => {}
        Err(error) => s.toast_bad("The list of files did not open", error.to_string()),
    }
}

/// Reads a package that was chosen or dropped, and shows what it asks for.
pub fn review_path(s: &mut State, path: PathBuf) {
    s.aside(
        move || package::open(&path),
        |s, opened| match opened {
            Ok(found) => {
                at(s).error = None;
                at(s).review = Some(found);
                s.show(review);
            }
            Err(error) => s.toast_bad("It cannot be installed", error),
        },
    );
}

pub fn ask_repo(s: &mut State) {
    at(s).error = None;
    s.show(repo);
}

fn start<F>(s: &mut State, work: impl FnOnce(lapis_launcher_core::Backend) -> F + Send + 'static)
where
    F: Future<Output = Result<InstalledExtension, lapis_engine::EngineError>> + Send,
{
    if std::mem::replace(&mut at(s).busy, true) {
        return;
    }
    at(s).error = None;
    s.ask(work, |s, answer| {
        at(s).busy = false;
        match answer {
            Ok(done) => {
                dev::log(s, format!("{}: installed {}", done.id, done.version));
                s.form.forget("get.ext.");
                at(s).review = None;
                // An update over one that was on leaves it on.
                if done.enabled {
                    s.close_dialog();
                    s.toast(format!("Installed {}", done.display_name), "It is on");
                } else {
                    at(s).fresh = Some(done.into());
                    s.show(fresh);
                }
                load(s);
                actions::reread(s);
            }
            Err(error) if s.dialog.is_some() => at(s).error = Some(error),
            Err(error) => s.toast_bad("It was not installed", error),
        }
    });
}

fn install_package(s: &mut State) {
    let Some((package, _)) = at(s).review.clone() else {
        return;
    };
    let path = package.path().to_string_lossy().into_owned();
    start(s, move |backend| async move {
        match package {
            Package::Zip(_) => backend.install_extension_file(path).await,
            Package::Folder(_) => backend.install_extension_folder(path).await,
        }
    });
}

/// `owner/name`, also out of a pasted GitHub address.
fn repository(text: &str) -> Option<String> {
    let rest = text.trim().trim_end_matches('/');
    let rest = rest.strip_prefix("https://").unwrap_or(rest);
    let rest = rest.strip_prefix("github.com/").unwrap_or(rest);
    let mut parts = rest.trim_end_matches(".git").split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    let plain = |p: &str| {
        let ok = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
        !p.is_empty() && p.chars().all(ok)
    };
    (parts.next().is_none() && plain(owner) && plain(name)).then(|| format!("{owner}/{name}"))
}

fn install_repo(s: &mut State) {
    let Some(repo) = repository(s.form.get(REPO)) else {
        at(s).error = Some("Write the repository as owner/name.".into());
        return;
    };
    let source = InstallSourceDto {
        repo,
        tag: s.form.filled(TAG),
        tag_prefix: None,
    };
    start(s, move |backend| async move {
        backend.install_extension(source).await
    });
}

/// What an extension may touch, one line each.
pub fn permissions(list: &[String]) -> El {
    let mut lines = col().w_full().gap(8.0);
    for permission in list {
        let (glyph, words) = card::permission(permission);
        lines = lines.child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(rune::icon(glyph, 16.0).color(amber()))
                .child(text(words).font(BODY).color(ink())),
        );
    }
    if list.is_empty() {
        lines = lines.child(
            text("It asks for no special access.")
                .font(BODY)
                .color(ink()),
        );
    }
    lines
}

fn buttons(s: &State, yes: &str, then: fn(&mut State)) -> El {
    let busy = s.areas.get.ext.install.busy;
    row()
        .gap(10.0)
        .child(
            button("install-no", &icons::CLOSE, "Not now")
                .h(38.0)
                .on_press(|s: &mut State| s.close_dialog()),
        )
        .child(act(
            primary("install-yes", if busy { "Installing…" } else { yes }),
            !busy,
            then,
        ))
}

fn failed(s: &State, body: El) -> El {
    match &s.areas.get.ext.install.error {
        Some(error) => body.child(trouble(format!("It was not installed. {error}"))),
        None => body,
    }
}

const TRUST: &str = "An extension is a program that runs with your account. Install only what \
     you trust.";

fn review(s: &State) -> El {
    let Some((package, manifest)) = &s.areas.get.ext.install.review else {
        return el();
    };
    let title = format!("Install {}?", manifest.display_name);
    let (label, _, _) = card::kind(&manifest.kind);
    let mut body = col()
        .w_full()
        .gap(14.0)
        .child(
            col()
                .w_full()
                .child(fact("Kind", label))
                .child(fact("Version", manifest.version.clone()))
                .child(fact("From", package.path().display().to_string())),
        )
        .child(permissions(&manifest.permissions));
    if let Some(now) = s.areas.get.ext.item(&manifest.id) {
        body = body.child(note(format!(
            "It takes the place of version {}, which is installed now. Its settings stay.",
            now.version
        )));
    }
    body = body.child(note(TRUST));
    dialog_card(
        &title,
        500.0,
        failed(s, body),
        buttons(s, "Install", install_package),
    )
}

fn repo(s: &State) -> El {
    let body = col()
        .w_full()
        .gap(14.0)
        .child(labelled(
            "Repository",
            "On GitHub, with the extension's zip in its releases.",
            field_enter(s, REPO, "owner/name", |s, _| install_repo(s)),
        ))
        .child(labelled(
            "Release",
            "Leave empty for the newest.",
            field_enter(s, TAG, "v1.0.0", |s, _| install_repo(s)),
        ))
        .child(note(format!(
            "{TRUST} What it may touch is only known once it is here, so it is shown then, \
             before you turn it on."
        )));
    dialog_card(
        "Install from GitHub",
        500.0,
        failed(s, body),
        buttons(s, "Install", install_repo),
    )
}

/// Installed, and off: the moment to say what turning it on allows.
fn fresh(s: &State) -> El {
    let Some(item) = &s.areas.get.ext.install.fresh else {
        return el();
    };
    let id = item.id.clone();
    let mut body = col()
        .w_full()
        .gap(14.0)
        .child(note(
            "It is installed and off. Turned on, it may do the following.",
        ))
        .child(permissions(&item.permissions));
    let mut line = row().gap(10.0).child(
        button("fresh-later", &icons::CLOSE, "Leave it off")
            .h(38.0)
            .on_press(|s: &mut State| s.close_dialog()),
    );
    match &item.problem {
        Some(problem) => body = body.child(trouble(problem.clone())),
        None => {
            line = line.child(
                primary("fresh-on", "Turn it on").on_press(move |s: &mut State| {
                    s.close_dialog();
                    actions::flip(s, &id, true);
                }),
            );
        }
    }
    dialog_card(&item.name, 500.0, body, line)
}

#[cfg(test)]
mod tests {
    use super::repository;

    #[test]
    fn repositories_are_read_from_names_and_addresses() {
        let want = Some("owner/some.name".to_string());
        assert_eq!(repository(" owner/some.name "), want);
        assert_eq!(repository("https://github.com/owner/some.name.git"), want);
        assert_eq!(repository("https://github.com/owner/some.name/"), want);
        for bad in ["owner", "owner/", "a/b/c", "https://other.com/a/b", "a b/c"] {
            assert_eq!(repository(bad), None, "{bad}");
        }
    }
}
