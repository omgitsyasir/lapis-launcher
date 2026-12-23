//! Showing, hiding and resizing the overlay, and the hotkeys that ask for it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rune::{OverlayHandle, Tx};

use crate::hud::Hud;
use crate::system;

/// The card's own exit plays within it.
pub const FADE: Duration = Duration::from_millis(200);

/// What the ticker needs to know without asking the UI thread.
#[derive(Default)]
pub struct Flags {
    pub visible: AtomicBool,
    pub expanded: AtomicBool,
}

/// The app's state: it has no window of its own, only the overlay.
#[derive(Default)]
pub struct Control {
    pub overlay: Option<OverlayHandle<Hud>>,
    pub flags: Arc<Flags>,
}

impl Control {
    pub fn set_visible(&self, visible: bool) {
        let Some(overlay) = &self.overlay else { return };
        self.flags.visible.store(visible, Ordering::Relaxed);
        if visible {
            // The game may have moved to another monitor since.
            overlay.set_display(system::game_display());
        }
        overlay.update(move |hud, tx| {
            hud.shown = visible;
            if visible {
                hud.tick(Instant::now(), system::clock(), None);
            }
            tx.animated();
        });
        if visible {
            overlay.show();
        } else {
            overlay.fade_out(FADE);
        }
    }

    fn set_expanded(&self, expanded: bool) {
        let Some(overlay) = &self.overlay else { return };
        self.flags.expanded.store(expanded, Ordering::Relaxed);
        overlay.update(move |hud, tx| {
            hud.set_expanded(expanded, Instant::now());
            tx.animated();
        });
    }
}

pub fn on_toggle(control: &mut Control, _: &mut Tx) {
    let visible = control.flags.visible.load(Ordering::Relaxed);
    control.set_visible(!visible);
}

/// Resizes the card; while it is hidden, shows it as it was.
pub fn on_mode(control: &mut Control, _: &mut Tx) {
    if control.flags.visible.load(Ordering::Relaxed) {
        let expanded = control.flags.expanded.load(Ordering::Relaxed);
        control.set_expanded(!expanded);
    } else {
        control.set_visible(true);
    }
}
