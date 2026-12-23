//! Which corner of the screen the HUD keeps to.

use rune::{Align, ScreenEdge};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    /// The shipped HUD's toasts are at the bottom right, so the default keeps clear of them.
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "top-left" => Self::TopLeft,
            "top-right" => Self::TopRight,
            "bottom-left" => Self::BottomLeft,
            "bottom-right" => Self::BottomRight,
            _ => return None,
        })
    }

    pub fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopRight)
    }

    pub fn is_left(self) -> bool {
        matches!(self, Self::TopLeft | Self::BottomLeft)
    }

    pub fn edge(self) -> ScreenEdge {
        if self.is_top() {
            ScreenEdge::Top
        } else {
            ScreenEdge::Bottom
        }
    }

    pub fn align(self) -> Align {
        if self.is_left() {
            Align::Start
        } else {
            Align::End
        }
    }

    /// The `El::pin` arguments that hold the card `gap` from this corner of its window.
    pub fn pins(self, gap: f32) -> [Option<f32>; 4] {
        let at = |on: bool| on.then_some(gap);
        [
            at(self.is_left()),
            at(self.is_top()),
            at(!self.is_left()),
            at(!self.is_top()),
        ]
    }
}
