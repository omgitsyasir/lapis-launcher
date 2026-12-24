//! Settings → Downloads.

use rune::{El, col, row};

use super::queue_rules::LIMITS;
use crate::icons;
use crate::state::{Page, State};
use crate::views::controls::*;

/// The engine has no way to slow a transfer, and saying otherwise would mislead.
pub const LIMIT_NOTE: &str = "Kept for when the engine can hold a download back. This version \
     cannot, so downloads run at full speed whatever is chosen here.";

pub fn view(s: &State, _: f32) -> El {
    let now = s.ui.transfer_global_speed_limit_kbps.to_string();
    let limit = choice("get-limit-all", &LIMITS, &now, |s, value| {
        s.ui.transfer_global_speed_limit_kbps = value.parse().unwrap_or(0);
        s.save_ui();
    });
    let own = s.ui.transfer_speed_limits.len();
    let mut speed = section("Speed").child(labelled("Limit for all downloads", LIMIT_NOTE, limit));
    if own > 0 {
        speed = speed.child(setting(
            "Limits of their own",
            &format!("{own} downloads have one, set in their details."),
            button("limits-clear", &icons::CLOSE, "Remove them").on_press(|s: &mut State| {
                s.ui.transfer_speed_limits.clear();
                s.save_ui();
            }),
        ));
    }
    col().w_full().gap(16.0).child(speed).child(
        section("Where games come from")
            .child(note(
                "Lapis installs games from your own Lapis servers and hands other Steam \
                     games to Steam. New games go beside the ones you already have, in a \
                     folder of their own; the install dialog shows it first and lets you \
                     change it. Lapis never installs into a folder that holds something else.",
            ))
            .child(
                row()
                    .gap(8.0)
                    .child(
                        button("to-downloads", &icons::DOWNLOAD, "Open Downloads")
                            .on_press(|s: &mut State| s.visit(Page::Transfers)),
                    )
                    .child(
                        button("to-servers", &icons::SERVER, "Sync & servers")
                            .on_press(|s: &mut State| crate::areas::Section::Sync.enter(s)),
                    ),
            ),
    )
}
