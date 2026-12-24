//! The right-click menu of a game, on every tile and row that shows one. It is the system's
//! own pop-up menu; the Menu key and Shift+F10 open it for the focused tile.

use rune::{El, PointerPress, PopupItem, PopupMenu, Tx};

use super::{bulk, choose, details, memo};
use crate::live::Run;
use crate::state::{State, Tab};
use crate::views::primary;

/// Lets a tile open the menu of its game.
pub fn on(tile: El, index: usize) -> El {
    tile.on_secondary_press(move |s: &mut State, press: PointerPress, tx: &mut Tx| {
        let Some(id) = s.games.get(index).map(|g| g.id.clone()) else {
            return;
        };
        let menu = build(s, index);
        tx.popup_menu(menu, press, move |s: &mut State, picked, tx| {
            // The library may have been read again while the menu was open.
            let index = s.games.iter().position(|g| g.id == id);
            if let (Some(index), Some(picked)) = (index, picked) {
                pick(s, index, picked, tx);
            }
        });
    })
}

pub fn build(s: &State, index: usize) -> PopupMenu {
    let library = memo::index(s);
    let (Some(game), Some(row)) = (s.games.get(index), memo::row(s, &library, index)) else {
        return PopupMenu::new();
    };
    let item = PopupItem::new;
    // What needs a record of the engine is grey for a demo game.
    let known = row.facts.id.is_some();
    let first = match s.run(game) {
        Some(Run::Running | Run::Paused) => item("stop", "Stop"),
        Some(_) => item("wait", "Starting or stopping…").enabled(false),
        None if s.job(game).is_some() => item("wait", "Installing…").enabled(false),
        None if game.installed => item("play", "Play"),
        None if primary::unready(s, game) => item("setup", "Set up…"),
        None => item("install", "Install…").enabled(known),
    };
    let folder = s.entity(index).is_some_and(|g| g.install_dir.is_some());
    let chosen = s.areas.library.selected.contains(game.record());
    let name = |on: bool, yes: &'static str, no: &'static str| if on { yes } else { no };
    PopupMenu::new()
        .item(first)
        .item(item("open", "Open details"))
        .separator()
        .item(item(
            "favourite",
            name(row.favourite, "Remove from favourites", "Add to favourites"),
        ))
        .item(item("pin", name(row.pinned, "Unpin", "Pin")))
        .item(
            item(
                "hide",
                name(row.facts.hidden, "Show in the library again", "Hide"),
            )
            .enabled(known),
        )
        .item(item("select", name(chosen, "Deselect", "Select")))
        .separator()
        .item(item("edit", "Edit…"))
        .item(item("saves", "Saves"))
        .item(item("launch", "Launch options"))
        .item(item("refresh", "Refresh details from the store").enabled(known))
        .separator()
        .item(item("folder", "Open install folder").enabled(folder))
        .item(item("copy", "Copy game ID"))
        .separator()
        .item(
            item("remove", "Uninstall or remove…")
                .enabled(known)
                .destructive(true),
        )
}

fn tab(s: &mut State, index: usize, tab: Tab) {
    s.open(index, "none");
    s.show_tab(index, tab);
}

pub fn pick(s: &mut State, index: usize, picked: &str, tx: &mut Tx) {
    if picked == "copy" {
        if let Some(record) = s.games.get(index).map(|g| g.record().to_string()) {
            tx.copy(record.clone());
            s.toast("Copied the game ID", record);
        }
        return;
    }
    act(s, index, picked);
}

/// What an item does, apart from those that need the window.
pub fn act(s: &mut State, index: usize, picked: &str) {
    let Some(record) = s.games.get(index).map(|g| g.record().to_string()) else {
        return;
    };
    match picked {
        "play" => s.play(index),
        "stop" => s.stop(index),
        "install" => s.ask_install(index),
        "setup" => primary::set_up(s, index),
        "open" => s.open(index, "none"),
        "favourite" => s.toggle_favourite(index),
        "pin" => choose::pin(s, &[record], !s.pinned(index)),
        "hide" => {
            let hidden = memo::index(s).facts.get(index).is_some_and(|f| f.hidden);
            details::change(s, vec![record], details::Change::Hidden(!hidden), true);
        }
        "select" => bulk::toggle(s, index),
        // The dialogs that take a game away live on its Edit tab.
        "edit" | "remove" => tab(s, index, Tab::Edit),
        "saves" => tab(s, index, Tab::Saves),
        "launch" => tab(s, index, Tab::Launch),
        "refresh" => bulk::refresh(s, vec![record]),
        "folder" => open_folder(s, index),
        _ => {}
    }
}

fn open_folder(s: &mut State, index: usize) {
    let Some(folder) = s.entity(index).and_then(|g| g.install_dir.clone()) else {
        s.toast_bad("No folder to open", "The game is not installed here");
        return;
    };
    s.ask(
        |backend| async move { backend.open_dir(folder).await },
        |s, answer| {
            if let Err(why) = answer {
                s.toast_bad("The folder did not open", why);
            }
        },
    );
}
