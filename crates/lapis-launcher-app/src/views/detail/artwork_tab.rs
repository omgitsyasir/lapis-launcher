//! Embedded Artwork tab inside the game Edit page: shows current cover, hero, logo, and icon
//! overrides with a shortcut into the full artwork picker dialog.

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ObjectFit, ParentElement, Styled,
    StyledImage, div, img, px,
};
use gpui_kit::component::{
    ActiveTheme, Sizable,
    button::{Button, ButtonVariants},
};
use lapis_domain::{GameEntity, MediaOverride};

use super::artwork_picker::cached_preview;
use super::{GameDetailView, detail_card, lucide_icon};

const SLOTS: [(&str, &str); 5] = [
    ("Cover", "Poster art shown on cards and the library."),
    ("Hero / Background", "Wide banner behind the game header."),
    (
        "Logo",
        "Transparent game logo; fallback title when a game has no capsule.",
    ),
    ("Icon", "Small square icon used in lists and Discord."),
    (
        "Capsule",
        "616x353 landscape capsule with the title logo (Home, game headers, library rows).",
    ),
];

pub fn render_artwork_tab(
    view: &GameDetailView,
    game: &GameEntity,
    cx: &mut Context<GameDetailView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let (fg, muted, border) = (
        theme.colors.foreground,
        theme.colors.muted_foreground,
        theme.colors.border,
    );
    let accent = crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1);
    let previews = [
        cached_preview(game.effective.cover.as_ref(), &view.image_cache),
        cached_preview(game.effective.background.as_ref(), &view.image_cache),
        cached_preview(game.effective.logo.as_ref(), &view.image_cache),
        cached_preview(game.effective.icon.as_ref(), &view.image_cache),
        cached_preview(game.effective.header.as_ref(), &view.image_cache),
    ];
    let overrides = [
        &game.user.cover,
        &game.user.background,
        &game.user.logo,
        &game.user.icon,
        &game.user.header,
    ];

    let mut grid = div()
        .flex()
        .flex_wrap()
        .items_stretch()
        .gap(px(14.0))
        .w_full();
    for (i, (label, hint)) in SLOTS.iter().enumerate() {
        let contain = matches!(i, 2..=4);
        let preview: AnyElement = match &previews[i] {
            Some(image) => img(image.clone())
                .w_full()
                .h(px(156.0))
                .rounded(px(8.0))
                .object_fit(if contain {
                    ObjectFit::Contain
                } else {
                    ObjectFit::Cover
                })
                .into_any_element(),
            None => div()
                .w_full()
                .h(px(156.0))
                .rounded(px(8.0))
                .bg(theme.colors.background.opacity(0.7))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(muted)
                .child("No preview")
                .into_any_element(),
        };
        let (status, is_custom) = match overrides[i] {
            None => ("Using store artwork".to_string(), false),
            Some(MediaOverride::Remote { url }) => (format!("Custom URL: {url}"), true),
            Some(MediaOverride::Local { path, .. }) => (format!("Custom file: {path}"), true),
        };
        grid = grid.child(
            div()
                .flex_1()
                .min_w(px(200.0))
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .p(px(12.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(border.opacity(0.0))
                .bg(theme.colors.background.opacity(0.4))
                .hover(move |s| s.border_color(border))
                .child(preview)
                .child(div().text_sm().text_color(fg).child(*label))
                .child(div().text_xs().text_color(muted).child(*hint))
                .child(
                    div()
                        .text_xs()
                        .text_color(if is_custom { accent } else { muted })
                        .truncate()
                        .child(status),
                ),
        );
    }

    detail_card(theme.colors.secondary, border)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(lucide_icon("icons/image.svg", 15.0).text_color(accent))
                                .child(div().text_base().text_color(fg).child("Artwork")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Override store art with a local file or an https URL."),
                        ),
                )
                .child(
                    Button::new("artwork-tab-change")
                        .primary()
                        .small()
                        .icon(lucide_icon("icons/image.svg", 13.0))
                        .label("Change artwork")
                        .on_click(
                            cx.listener(|this, _, window, cx| this.open_artwork_dialog(window, cx)),
                        ),
                ),
        )
        .child(grid)
}
