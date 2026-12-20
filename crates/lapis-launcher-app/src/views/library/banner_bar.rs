//! Steam banner customization controls (density, art choice, hover mode, badges).

use gpui::{
    Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use gpui_kit::component::theme::Theme;

use super::banner::{BannerArt, BannerConfig, BannerDensity, BannerHover};
use crate::state::LauncherState;

pub(super) fn render_banner_controls(
    entity: &Entity<LauncherState>,
    banner: BannerConfig,
    theme: &Theme,
) -> impl IntoElement + use<> {
    let density_group = control_group("Density", theme, |group| {
        let mut group = group;
        for &density in BannerDensity::ALL {
            let active = banner.density == density;
            let entity = entity.clone();
            group = group.child(
                pill_button(
                    ("banner-density", density as usize),
                    density.label(),
                    active,
                    theme,
                )
                .on_click(move |_, _, cx| {
                    entity.update(cx, |s, cx| s.set_banner_density(density, cx));
                }),
            );
        }
        group
    });

    let art_group = control_group("Art", theme, |group| {
        let mut group = group;
        for &art in BannerArt::ALL {
            let active = banner.art == art;
            let entity = entity.clone();
            group = group.child(
                pill_button(("banner-art", art as usize), art.label(), active, theme).on_click(
                    move |_, _, cx| {
                        entity.update(cx, |s, cx| s.set_banner_art(art, cx));
                    },
                ),
            );
        }
        group
    });

    let hover_group = control_group("Hover", theme, |group| {
        let mut group = group;
        for &hover in BannerHover::ALL {
            let active = banner.hover == hover;
            let entity = entity.clone();
            group = group.child(
                pill_button(
                    ("banner-hover", hover as usize),
                    hover.label(),
                    active,
                    theme,
                )
                .on_click(move |_, _, cx| {
                    entity.update(cx, |s, cx| s.set_banner_hover(hover, cx));
                }),
            );
        }
        group
    });

    let badges_entity = entity.clone();
    let badges_active = banner.show_badges;
    let badges = pill_button(("banner-badges", 0), "Badges", badges_active, theme).on_click(
        move |_, _, cx| {
            badges_entity.update(cx, |s, cx| s.set_banner_show_badges(!badges_active, cx));
        },
    );

    div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(10.0))
        .child(density_group)
        .child(art_group)
        .child(hover_group)
        .child(badges)
}

fn control_group(
    label: &'static str,
    theme: &Theme,
    build: impl FnOnce(gpui::Div) -> gpui::Div,
) -> gpui::Div {
    let group = div().flex().items_center().gap(px(4.0));
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(build(group))
}

fn pill_button(
    id: (&'static str, usize),
    label: &'static str,
    active: bool,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(if active {
            theme.colors.primary.opacity(0.55)
        } else {
            theme.colors.border
        })
        .bg(if active {
            theme.colors.primary.opacity(0.16)
        } else {
            theme.colors.secondary
        })
        .text_xs()
        .text_color(if active {
            theme.colors.primary
        } else {
            theme.colors.muted_foreground
        })
        .cursor_pointer()
        .hover(|s| s.border_color(theme.colors.primary.opacity(0.6)))
        .child(label)
}
