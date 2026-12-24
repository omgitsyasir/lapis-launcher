//! The local HTTP API: switching it, its port and its access token.

use rune::{El, Tx, col, text};

use super::wrap;
use crate::icons;
use crate::logic::api_host::{self, ApiHost, PORT_MIN, TOKEN_MIN};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const PORT: &str = "system.port";

#[derive(Default)]
pub struct Api {
    host: Option<ApiHost>,
    problem: Option<String>,
    /// Counts the starts, so that a late answer does not undo a newer choice.
    turn: u32,
    shows_token: bool,
}

/// Starts the API if the settings ask for it.
pub fn resume(s: &mut State) {
    if s.ui.api_enabled && !s.prefs.frozen && s.areas.system.api.host.is_none() {
        restart(s);
    }
}

fn token(s: &mut State) -> String {
    let good =
        s.ui.api_token
            .clone()
            .filter(|t| t.trim().len() >= TOKEN_MIN);
    good.unwrap_or_else(|| {
        let made = api_host::generate_api_token();
        s.ui.api_token = Some(made.clone());
        s.save_ui();
        made
    })
}

/// Stops the API and starts it again if it is on. A port that is taken leaves the setting
/// as it is, so that the next start tries once more.
pub fn restart(s: &mut State) {
    let api = &mut s.areas.system.api;
    api.host = None;
    api.problem = None;
    api.turn += 1;
    let turn = api.turn;
    if !s.ui.api_enabled {
        return;
    }
    let (port, token) = (s.ui.api_port, token(s));
    s.ask(
        move |backend| async move { Ok(ApiHost::start(backend, port, token).await) },
        move |s, started| {
            if s.areas.system.api.turn != turn {
                return;
            }
            match started.and_then(|s| s) {
                Ok(host) => {
                    s.log(format!("The local API answers on port {}", host.port));
                    s.areas.system.api.host = Some(host);
                }
                Err(error) => {
                    s.areas.system.api.problem = Some(error.clone());
                    s.toast_bad("The local API did not start", error);
                }
            }
        },
    );
}

fn flip(s: &mut State) {
    s.ui.api_enabled = !s.ui.api_enabled;
    s.save_ui();
    restart(s);
}

fn set_port(s: &mut State) {
    let typed = s.form.get(PORT).trim().parse::<u16>();
    match typed.ok().filter(|port| *port >= PORT_MIN) {
        Some(port) => {
            s.ui.api_port = port;
            s.save_ui();
            restart(s);
        }
        None => s.toast_bad("That is not a port", "Type a number from 1024 to 65535"),
    }
}

fn renew(s: &mut State) {
    let detail = "Programs that use the present token stop working until they get the new one.";
    s.confirm(
        "Make a new access token?",
        detail,
        "Make a new one",
        false,
        |s| {
            s.ui.api_token = Some(api_host::generate_api_token());
            s.save_ui();
            restart(s);
            s.toast(
                "New access token",
                "Copy it into the programs that use the API",
            );
        },
    );
}

pub fn fill_form(s: &mut State) {
    s.form.set(PORT, s.ui.api_port.to_string());
}

fn code(words: String) -> El {
    text(words)
        .font(LABEL.lh(18.0))
        .color(ink())
        .wrap()
        .selectable(true)
}

pub fn card(s: &State) -> El {
    let api = &s.areas.system.api;
    let on = s.ui.api_enabled;
    let card = section("Local API").child(toggle(
        "api",
        "Let programs on this computer use Lapis",
        "A small web server that only this computer reaches, and only with the access token.",
        on,
        flip,
    ));
    if !on {
        return card;
    }
    let state = match (&api.host, &api.problem) {
        (Some(host), _) => {
            note(format!("Answering on {}", api_host::base_url(host.port))).color(green())
        }
        (None, Some(problem)) => note(problem.clone()).color(red()),
        (None, None) => note("Starting…"),
    };
    let base = api_host::base_url(s.ui.api_port);
    let secret = s.ui.api_token.as_deref().unwrap_or_default();
    let shown = if api.shows_token {
        secret.to_string()
    } else {
        "•".repeat(24)
    };
    let port = wrap()
        .center_y()
        .child(field_enter(s, PORT, "Port", |s, _| set_port(s)).w(120.0))
        .child(button("api-port", &icons::CHECK, "Use this port").on_press(set_port));
    let token = col().w_full().gap(10.0).child(code(shown)).child(
        wrap()
            .child(button("api-copy", &icons::COPY, "Copy").on_press(
                |s: &mut State, tx: &mut Tx| {
                    let token = token(s);
                    // Kept out of the clipboard's history, and gone after a minute.
                    tx.copy_secret(token, std::time::Duration::from_secs(60));
                    s.toast(
                        "Access token copied",
                        "The clipboard forgets it in a minute",
                    );
                },
            ))
            .child(
                button(
                    "api-show",
                    &icons::KEY,
                    if api.shows_token { "Hide" } else { "Show" },
                )
                .on_press(|s: &mut State| {
                    let api = &mut s.areas.system.api;
                    api.shows_token = !api.shows_token;
                }),
            )
            .child(button("api-renew", &icons::REFRESH, "Make a new one").on_press(renew)),
    );
    let calls = col().w_full().gap(4.0).child(code(
        "GET /status   GET /games   POST /refresh   POST /launch?id=…   POST /install?id=…".into(),
    ));
    let example = format!("curl -H \"Authorization: Bearer TOKEN\" {base}/games");
    card.child(state)
        .child(labelled("Port", "From 1024 to 65535.", port))
        .child(labelled("Access token", "Treat it like a password.", token))
        .child(labelled(
            "What it answers",
            "A game is named by its id or its exact title. /install only uses your Lapis servers.",
            calls.child(code(example)),
        ))
}

#[cfg(test)]
impl Api {
    pub fn port(&self) -> Option<u16> {
        self.host.as_ref().map(|h| h.port)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn a_taken_port_leaves_the_setting_on() {
        let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut s = State::default();
        s.live.engine = Some(crate::engine::Engine::mock(Arc::new(|| {})).unwrap());
        s.ui.api_port = taken.local_addr().unwrap().port();
        flip(&mut s);
        let end = Instant::now() + Duration::from_secs(20);
        while s.areas.system.api.problem.is_none() && Instant::now() < end {
            s.take_news();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(s.areas.system.api.problem.is_some());
        assert!(s.ui.api_enabled && s.ui.api_token.is_some());
        drop(taken);
        restart(&mut s);
        while s.areas.system.api.port().is_none() && Instant::now() < end {
            s.take_news();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(s.areas.system.api.port(), Some(s.ui.api_port));
        flip(&mut s);
        assert!(s.areas.system.api.port().is_none());
    }
}
