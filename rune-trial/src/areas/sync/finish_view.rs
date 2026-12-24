//! What is left once a remote was made: signing in, a passphrase, or why it does not work yet.

use lapis_domain::{RemoteAction, RemoteState};
use lapis_engine::RemoteDto;
use rune::{El, col, icon, row, text};

use super::light::{backend, glyph_of};
use super::overview::resting;
use super::remotes::{self, AGAIN, PASS};
use super::setup;
use super::setup_view::{WIDTH, close, line};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{dialog_card, labelled, primary, secret};

pub fn view(s: &State, id: &str) -> El {
    let store = &s.areas.sync;
    let Some(remote) = store.remote(id) else {
        let gone = line("This remote is not there any more.", muted());
        return dialog_card("Connect storage", WIDTH, gone, close("Close"));
    };
    let busy = store.busy.contains(id);
    let state = remote.status.state;
    let mut body = col().w_full().gap(16.0);
    let mut act = None;
    let waits_for_key = state == RemoteState::Locked;
    if state == RemoteState::AuthRequired {
        let waiting = store.signing_in.contains(id);
        body = body.child(line(
            if waiting {
                "Your browser shows the storage's own sign-in page. Sign in there and allow Lapis; this window notices by itself."
            } else {
                "Lapis opens the storage's own sign-in page in your browser. It never sees your password."
            },
            muted(),
        ));
        let label = match (busy, waiting) {
            (true, _) => "Opening…",
            (_, true) => "Open the page again",
            _ => "Sign in in the browser",
        };
        act = Some(press(label, busy, remote, remotes::authorize));
    } else if waits_for_key {
        let create = remote.status.action == Some(RemoteAction::Create);
        body = passphrase(s, body, create);
        let label = match (busy, create) {
            (true, _) => "One moment…",
            (_, true) => "Set the passphrase",
            _ => "Unlock",
        };
        act = Some(press(label, busy, remote, move |s, r| {
            remotes::unlock(s, r, create);
        }));
    } else if state == RemoteState::Ok {
        body = body.child(line(
            "Connected. Lapis syncs with it by itself from now on; you can close this.",
            muted(),
        ));
    } else {
        let message = remote
            .status
            .message
            .clone()
            .unwrap_or("Lapis cannot reach it yet.".into());
        body = body.child(line(message, amber()));
        act = Some(match remote.status.action {
            Some(RemoteAction::EditConfig) => press("Change its settings", busy, remote, |s, r| {
                setup::edit(s, &r.remote_id);
            }),
            _ => press("Try again", busy, remote, remotes::test),
        });
    }
    if let Some((good, words)) = store.said.get(id) {
        body = body.child(line(words.clone(), if *good { green() } else { red() }));
    }
    let done = state == RemoteState::Ok;
    let mut buttons = row()
        .gap(10.0)
        .child(close(if done { "Done" } else { "Later" }));
    if let Some(act) = act {
        buttons = buttons.child(act);
    }
    let head = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(icon(glyph_of(backend(remote)), 20.0).color(blue()))
        .child(
            text(remote.name.clone())
                .font(STRONG)
                .color(ink())
                .truncate(),
        );
    let title = match state {
        RemoteState::AuthRequired => "Sign in",
        RemoteState::Locked => "Passphrase",
        RemoteState::Ok => "Connected",
        _ => "Not connected yet",
    };
    dialog_card(
        title,
        500.0,
        col().w_full().gap(16.0).child(head).child(body),
        buttons,
    )
}

fn press(
    label: &str,
    busy: bool,
    remote: &RemoteDto,
    act: impl Fn(&mut State, &RemoteDto) + 'static,
) -> El {
    let remote = remote.clone();
    resting(primary("setup-act", label), busy).on_press(move |s: &mut State| act(s, &remote))
}

fn passphrase(s: &State, body: El, create: bool) -> El {
    if !create {
        return body
            .child(line(
                "This storage is encrypted. Type the passphrase you chose for it.",
                muted(),
            ))
            .child(labelled("Passphrase", "", secret(s, PASS, "Passphrase")));
    }
    body.child(line(
        "Choose a passphrase. Everything is encrypted with it before it leaves this computer, and your other devices ask for it once.",
        muted(),
    ))
    .child(line(
        "Write it down: nobody can recover it, and without it what is stored cannot be read.",
        amber(),
    ))
    .child(labelled("Passphrase", "", secret(s, PASS, "Passphrase")))
    .child(labelled("Once more", "", secret(s, AGAIN, "The same passphrase")))
}
