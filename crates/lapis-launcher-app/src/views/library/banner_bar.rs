//! Steam banner customization controls (density, art choice, hover mode, badges) built on
//! gpui-kit `ToggleGroup`/`Toggle`.

use gpui::{Div, Entity, IntoElement, ParentElement, Styled, div, px};
use gpui_kit::component::{
    Sizable, Size,
    button::{Toggle, ToggleGroup},
    theme::Theme,
};

use super::banner::{BannerArt, BannerConfig, BannerDensity, BannerHover};
use crate::state::LauncherState;

pub(super) fn render_banner_controls(
    entity: &Entity<LauncherState>,
    banner: BannerConfig,
    theme: &Theme,
) -> impl IntoElement + use<> {
    let density_entity = entity.clone();
    let density_group = control_group(
        "Density",
        theme,
        ToggleGroup::new("banner-density")
            .segmented()
            .single()
            .with_size(Size::XSmall)
            .children(BannerDensity::ALL.iter().map(|density| {
                Toggle::new(("banner-density", *density as usize))
                    .label(density.label())
                    .checked(banner.density == *density)
            }))
            .on_click(move |states: &Vec<bool>, _, cx| {
                if let Some(idx) = states.iter().position(|checked| *checked)
                    && let Some(density) = BannerDensity::ALL.get(idx).copied()
                {
                    density_entity.update(cx, |s, cx| s.set_banner_density(density, cx));
                }
            }),
    );

    let art_entity = entity.clone();
    let art_group = control_group(
        "Art",
        theme,
        ToggleGroup::new("banner-art")
            .segmented()
            .single()
            .with_size(Size::XSmall)
            .children(BannerArt::ALL.iter().map(|art| {
                Toggle::new(("banner-art", *art as usize))
                    .label(art.label())
                    .checked(banner.art == *art)
            }))
            .on_click(move |states: &Vec<bool>, _, cx| {
                if let Some(idx) = states.iter().position(|checked| *checked)
                    && let Some(art) = BannerArt::ALL.get(idx).copied()
                {
                    art_entity.update(cx, |s, cx| s.set_banner_art(art, cx));
                }
            }),
    );

    let hover_entity = entity.clone();
    let hover_group = control_group(
        "Hover",
        theme,
        ToggleGroup::new("banner-hover")
            .segmented()
            .single()
            .with_size(Size::XSmall)
            .children(BannerHover::ALL.iter().map(|hover| {
                Toggle::new(("banner-hover", *hover as usize))
                    .label(hover.label())
                    .checked(banner.hover == *hover)
            }))
            .on_click(move |states: &Vec<bool>, _, cx| {
                if let Some(idx) = states.iter().position(|checked| *checked)
                    && let Some(hover) = BannerHover::ALL.get(idx).copied()
                {
                    hover_entity.update(cx, |s, cx| s.set_banner_hover(hover, cx));
                }
            }),
    );

    let badges_entity = entity.clone();
    let badges = Toggle::new("banner-badges")
        .label("Badges")
        .checked(banner.show_badges)
        .on_click(move |checked: &bool, _, cx| {
            badges_entity.update(cx, |s, cx| s.set_banner_show_badges(*checked, cx));
        });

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

fn control_group(label: &'static str, theme: &Theme, control: impl IntoElement) -> Div {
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
        .child(control)
}
