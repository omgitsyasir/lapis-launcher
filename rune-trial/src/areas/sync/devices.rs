//! The computers that share this library.

use lapis_engine::DeviceDto;
use rune::{El, Tx, col, row, text};

use super::overview::resting;
use super::refresh;
use super::words::when;
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, field_enter, labelled, note, section};

const NAME: &str = "sync.device";

fn own(s: &State) -> Option<&DeviceDto> {
    s.areas.sync.devices.iter().find(|d| d.is_this_device)
}

/// Shows this device's name in its field until the player types there.
pub fn fill_name(s: &mut State) {
    if s.form.field(NAME).is_none()
        && let Some(name) = own(s).map(|d| d.name.clone())
    {
        s.form.set(NAME, name);
    }
}

pub fn rename(s: &mut State) {
    let Some(name) = s.form.filled(NAME) else {
        s.toast_bad("The name is empty", "Type a name for this computer");
        return;
    };
    s.ask(
        |backend| async move { backend.set_device_name(name).await },
        |s, answer| {
            match answer {
                Ok(()) => s.toast("Renamed", "Your other devices see it after the next sync"),
                Err(why) => s.toast_bad("The name did not change", why),
            }
            refresh(s);
        },
    );
}

fn forget(s: &mut State, device: &DeviceDto) {
    let (id, name) = (device.device_id.clone(), device.name.clone());
    s.confirm(
        format!("Forget {name}?"),
        "It leaves this list on all your devices. What it synced stays, and it comes back by itself if it syncs again.",
        "Forget",
        false,
        move |s| {
            s.ask(
                |backend| async move { backend.forget_device(id).await },
                move |s, answer| {
                    match answer {
                        Ok(()) => s.toast(format!("Forgot {name}"), "What it synced stays"),
                        Err(why) => s.toast_bad(format!("Could not forget {name}"), why),
                    }
                    refresh(s);
                },
            );
        },
    );
}

fn about(device: &DeviceDto) -> String {
    let os = match device.os.as_str() {
        "windows" => "Windows",
        "linux" => "Linux",
        "macos" => "macOS",
        other => other,
    };
    match device.last_sync_at.or(device.last_seen_at) {
        _ if device.is_this_device => format!("{os}  ·  this computer"),
        Some(at) => format!("{os}  ·  last synced {}", when(at)),
        None => format!("{os}  ·  not synced yet"),
    }
}

pub fn view(s: &State) -> El {
    let typed = s.form.get(NAME).trim();
    let same = own(s).is_some_and(|d| d.name == typed);
    let naming = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(
            field_enter(s, NAME, "This computer's name", |s, _: &mut Tx| rename(s))
                .w(300.0)
                .shrink(),
        )
        .child(
            resting(button("rename-device", &icons::CHECK, "Rename"), same)
                .on_press(|s: &mut State| rename(s)),
        );
    let mut whole = section("Devices").gap(14.0).child(labelled(
        "This computer is called",
        "The name your other devices show.",
        naming,
    ));
    if let Some(device) = own(s) {
        whole = whole.child(note(format!("Device ID {}", device.device_id)));
    }
    let others = s.areas.sync.devices.iter().filter(|d| !d.is_this_device);
    let mut any = false;
    for device in others {
        any = true;
        let at = device.clone();
        let glyph = if device.name.to_lowercase().contains("deck") {
            &icons::STEAM_DECK
        } else {
            &icons::DEVICE
        };
        whole = whole.child(
            row()
                .key(format!("device-{}", device.device_id))
                .w_full()
                .gap(14.0)
                .center_y()
                .child(super::overview::badge(glyph, muted(), 36.0))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(4.0)
                        .child(
                            text(device.name.clone())
                                .font(STRONG)
                                .color(ink())
                                .truncate(),
                        )
                        .child(text(about(device)).font(LABEL).color(muted())),
                )
                .child(
                    button(
                        &format!("forget-{}", device.device_id),
                        &icons::TRASH,
                        "Forget",
                    )
                    .on_press(move |s: &mut State| forget(s, &at)),
                ),
        );
    }
    if !any {
        whole = whole.child(note(
            "Other computers show here once they sync with the same remote.",
        ));
    }
    whole
}
