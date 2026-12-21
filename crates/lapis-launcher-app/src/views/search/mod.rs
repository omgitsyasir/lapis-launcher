//! Discover & Catalog Search view: search bar, tag discovery chips, and candidate results.

mod add_dialog;
mod header;
mod results;

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::Arc;

use gpui::{
    AnyElement, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, RenderImage, Styled, Subscription, Window, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Sizable, Size,
    input::{InputEvent, InputState},
    scroll::ScrollableElement,
    spinner::Spinner,
    theme::Theme,
};
use lapis_domain::{ArtworkImage, ArtworkKind, EffectiveDetails, GameEntity, GameState};
use lapis_engine::{EngineError, SearchCandidate, SearchResult, TagCatalog};

use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, Route, ToastTone};
use crate::widgets::LapisIcon;
use add_dialog::AddMode;

const DISCOVER_LIMIT: u32 = 24;
const NO_PROVIDER_CODE: &str = "metadata.noProvider";

/// Cached state of a remote Discover card artwork image.
pub(super) enum ArtState {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

/// Interactive catalog search and genre/tag discovery view.
pub struct SearchView {
    state: Entity<LauncherState>,
    query_input: Entity<InputState>,
    tags: Option<TagCatalog>,
    tags_loading: bool,
    results: Option<SearchResult>,
    results_loading: bool,
    active_tag_id: Option<String>,
    active_tag_name: Option<String>,
    adding_canonical_id: Option<String>,
    provider_unavailable: bool,
    error_message: Option<String>,
    search_seq: u64,
    art_cache: HashMap<String, ArtState>,
    _subscriptions: Vec<Subscription>,
}

impl SearchView {
    /// Creates the Discover & Catalog Search view and loads discovery tags on mount.
    pub fn new(state: Entity<LauncherState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query_input = cx.new(|cx| {
            let mut input = InputState::new(window, cx);
            input.set_placeholder("Search catalog by title, series, or store ID…", window, cx);
            input
        });

        let input_sub = cx.subscribe(
            &query_input,
            |this, _, event: &InputEvent, cx| match event {
                InputEvent::PressEnter {
                    secondary: false, ..
                } => this.submit_search(cx),
                InputEvent::Change => cx.notify(),
                _ => {}
            },
        );

        let state_sub = cx.observe(&state, |this, state, cx| {
            if this.provider_unavailable && has_active_metadata_provider(state.read(cx)) {
                this.provider_unavailable = false;
                this.load_tags(cx);
            }
            cx.notify();
        });

        let mut view = Self {
            state,
            query_input,
            tags: None,
            tags_loading: false,
            results: None,
            results_loading: false,
            active_tag_id: None,
            active_tag_name: None,
            adding_canonical_id: None,
            provider_unavailable: false,
            error_message: None,
            search_seq: 0,
            art_cache: HashMap::new(),
            _subscriptions: vec![input_sub, state_sub],
        };
        view.load_tags(cx);
        view
    }

    pub(super) fn load_tags(&mut self, cx: &mut Context<Self>) {
        self.tags_loading = true;
        self.error_message = None;
        cx.notify();

        let backend = self.state.read(cx).backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.discover_tags(None).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.tags_loading = false;
                    match res {
                        Ok(catalog) => {
                            let first_tag = catalog
                                .groups
                                .iter()
                                .flat_map(|g| g.tags.iter())
                                .next()
                                .map(|t| (t.id.clone(), t.name.clone()));
                            this.tags = Some(catalog);
                            this.provider_unavailable = false;
                            if this.results.is_none()
                                && this.active_tag_id.is_none()
                                && let Some((tag_id, tag_name)) = first_tag
                            {
                                this.select_tag(tag_id, tag_name, cx);
                            }
                        }
                        Err(err) if err.code == NO_PROVIDER_CODE => {
                            this.provider_unavailable = true
                        }
                        Err(err) => this.error_message = Some(err.message),
                    }
                    cx.notify();
                });
            },
        );
    }

    pub(super) fn submit_search(&mut self, cx: &mut Context<Self>) {
        let query = self.query_input.read(cx).value().trim().to_string();
        if query.is_empty() {
            self.state.update(cx, |s, cx| {
                s.push_toast("Enter a game title to search.", ToastTone::Info, cx);
            });
            return;
        }
        self.active_tag_id = None;
        self.active_tag_name = None;
        let backend = self.state.read(cx).backend.clone();
        self.run_catalog_query(
            async move { backend.search_games(query, DISCOVER_LIMIT, None).await },
            cx,
        );
    }

    pub(super) fn select_tag(&mut self, tag_id: String, tag_name: String, cx: &mut Context<Self>) {
        self.active_tag_id = Some(tag_id.clone());
        self.active_tag_name = Some(tag_name);
        let backend = self.state.read(cx).backend.clone();
        self.run_catalog_query(
            async move { backend.list_by_tag(tag_id, DISCOVER_LIMIT, None).await },
            cx,
        );
    }

    fn run_catalog_query<F>(&mut self, fut: F, cx: &mut Context<Self>)
    where
        F: Future<Output = Result<SearchResult, EngineError>> + Send + 'static,
    {
        self.search_seq = self.search_seq.wrapping_add(1);
        let seq = self.search_seq;
        self.results_loading = true;
        self.error_message = None;
        cx.notify();

        let weak = cx.entity().downgrade();
        spawn_with_result(cx, fut, move |res, cx| {
            let _ = weak.update(cx, |this, cx| {
                if this.search_seq == seq {
                    this.handle_search_response(res, cx);
                }
            });
        });
    }

    fn handle_search_response(
        &mut self,
        res: Result<SearchResult, EngineError>,
        cx: &mut Context<Self>,
    ) {
        self.results_loading = false;
        match res {
            Ok(result) => {
                // Evict decoded artwork from earlier searches; keep only the current result set.
                let keep: HashSet<String> = result
                    .candidates
                    .iter()
                    .filter_map(|item| {
                        item.candidate
                            .artwork
                            .capsule_url
                            .clone()
                            .or_else(|| item.candidate.artwork.cover_url.clone())
                    })
                    .collect();
                self.art_cache.retain(|url, _| keep.contains(url));
                self.queue_artwork_fetches(&result, cx);
                self.results = Some(result);
                self.provider_unavailable = false;
            }
            Err(err) if err.code == NO_PROVIDER_CODE => {
                self.provider_unavailable = true;
                self.results = None;
                self.art_cache.clear();
            }
            Err(err) => {
                self.error_message = Some(err.message);
            }
        }
        cx.notify();
    }

    pub(super) fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_seq = self.search_seq.wrapping_add(1);
        self.query_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.results = None;
        self.art_cache.clear();
        self.results_loading = false;
        self.active_tag_id = None;
        self.active_tag_name = None;
        self.error_message = None;
        cx.notify();
    }

    /// Opens a Discover candidate as a temporary Game Detail page (not added to the library).
    pub(super) fn view_candidate(&mut self, candidate: SearchCandidate, cx: &mut Context<Self>) {
        let mut game = GameEntity::new(candidate.canonical_id.clone(), candidate.title.clone());
        game.state = GameState::Available;
        // Enrich the preview with everything the catalog search already returned so the page
        // shows a real description, genres, tags, release year and store link.
        game.metadata.short_description = candidate.short_description.clone();
        game.metadata.description = candidate.short_description.clone();
        game.metadata.tags = candidate.tags.clone();
        game.metadata.genres = candidate.tags.iter().take(4).cloned().collect();
        if let Some(year) = candidate.release_year
            && let Some(date) = chrono::NaiveDate::from_ymd_opt(i32::from(year), 1, 1)
                .and_then(|d| d.and_hms_opt(0, 0, 0))
        {
            game.metadata.released_on = Some(chrono::DateTime::from_naive_utc_and_offset(
                date,
                chrono::Utc,
            ));
        }
        let canonical = candidate.canonical_id.to_string();
        if let Some(app_id) = canonical.strip_prefix("steam:") {
            game.metadata.store_url = Some(format!("https://store.steampowered.com/app/{app_id}"));
        }
        let art = &candidate.artwork;
        let image = |kind: ArtworkKind, url: Option<&String>| {
            url.map(String::as_str)
                .filter(|u| !u.is_empty())
                .map(|u| ArtworkImage {
                    remote_url: Some(u.to_owned()),
                    ..ArtworkImage::new(kind)
                })
        };
        let mut images = Vec::new();
        if let Some(img) = image(ArtworkKind::Poster, art.cover_url.as_ref()) {
            images.push(img);
        }
        if let Some(img) = image(
            ArtworkKind::Header,
            art.header_url.as_ref().or(art.capsule_url.as_ref()),
        ) {
            images.push(img);
        }
        if let Some(img) = image(ArtworkKind::Hero, art.hero_url.as_ref()) {
            images.push(img);
        }
        game.artwork.images = images;
        game.effective = EffectiveDetails::of(&game);
        self.state.update(cx, |s, cx| s.open_preview_game(game, cx));
    }

    /// Adds a Discover candidate to the library: either as a catalogue entry or by opening the
    /// Smart Install wizard to acquire it.
    fn add_candidate(
        &mut self,
        canonical_id: String,
        title: String,
        mode: AddMode,
        cx: &mut Context<Self>,
    ) {
        if self.adding_canonical_id.is_some() {
            return;
        }
        self.adding_canonical_id = Some(canonical_id.clone());
        cx.notify();

        let backend = self.state.read(cx).backend.clone();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move { backend.add_catalog_game(canonical_id, title).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.adding_canonical_id = None;
                    match res {
                        Ok(game) => {
                            let game_id = game.id;
                            let game_title = game.title.clone();
                            this.state.update(cx, |s, cx| {
                                if !s.games.iter().any(|g| g.id == game_id) {
                                    s.games.push(game);
                                }
                                s.refresh_games(cx);
                                let message = match mode {
                                    AddMode::Catalogue => {
                                        format!("Added {game_title} to catalogue")
                                    }
                                    AddMode::Acquire => {
                                        format!("Added {game_title} to library")
                                    }
                                };
                                s.push_toast(message, ToastTone::Success, cx);
                                s.navigate(Route::GameDetail(game_id), cx);
                                if mode == AddMode::Acquire {
                                    s.open_install_wizard(game_id, false, cx);
                                }
                                s.import_existing_saves(game_id, true, cx);
                            });
                        }
                        Err(err) => {
                            this.state.update(cx, |s, cx| {
                                s.push_toast(err.message, ToastTone::Error, cx)
                            });
                        }
                    }
                    cx.notify();
                });
            },
        );
    }

    fn queue_artwork_fetches(&mut self, results: &SearchResult, cx: &mut Context<Self>) {
        let data_dir = self.state.read(cx).backend.data_dir();
        for item in &results.candidates {
            let Some(url) = item
                .candidate
                .artwork
                .capsule_url
                .as_deref()
                .or(item.candidate.artwork.cover_url.as_deref())
                .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
            else {
                continue;
            };
            if self.art_cache.contains_key(url) {
                continue;
            }
            let url_owned = url.to_string();
            self.art_cache.insert(url_owned.clone(), ArtState::Loading);
            let fetch_url = url_owned.clone();
            let cache_dir = data_dir.clone();
            let weak = cx.entity().downgrade();
            spawn_with_result(
                cx,
                async move {
                    tokio::task::spawn_blocking(move || {
                        crate::image_cache::load_render_image_cached(
                            &fetch_url,
                            cache_dir.as_deref(),
                        )
                    })
                    .await
                    .ok()
                    .flatten()
                },
                move |maybe_img, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        // Discard completions for searches whose artwork was already evicted.
                        if !matches!(this.art_cache.get(&url_owned), Some(ArtState::Loading)) {
                            return;
                        }
                        let next = maybe_img.map_or(ArtState::Failed, ArtState::Ready);
                        this.art_cache.insert(url_owned, next);
                        cx.notify();
                    });
                },
            );
        }
    }

    fn render_body(
        &self,
        view: &Entity<Self>,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = self.state.read(cx);
        let no_provider = self.provider_unavailable
            || (state.extensions.is_some() && !has_active_metadata_provider(state));
        if no_provider {
            return header::render_provider_unavailable(&self.state, view, theme);
        }
        if self.results_loading {
            let msg = self.active_tag_name.as_ref().map_or_else(
                || "Searching catalog…".to_string(),
                |n| format!("Loading {n} titles…"),
            );
            let spinner = Spinner::new()
                .with_size(Size::Medium)
                .color(theme.colors.primary)
                .into_any_element();
            return header::notice_card(theme, Some(spinner), None, "Fetching catalog", msg, None);
        }
        if let Some(err) = &self.error_message {
            let icon = Some((LapisIcon::CloudAlert, theme.colors.danger));
            return header::notice_card(
                theme,
                None,
                icon,
                "Catalog request failed",
                err.clone(),
                None,
            );
        }
        if let Some(results) = &self.results {
            return results::render_results(
                results,
                self.active_tag_name.as_deref(),
                &state.games,
                self.adding_canonical_id.as_deref(),
                &self.art_cache,
                view,
                &self.state,
                theme,
            );
        }
        header::notice_card(
            theme,
            None,
            Some((LapisIcon::ArcadeCompass, theme.colors.primary)),
            "Search the catalog or pick a tag",
            "Enter a title above or select a genre chip to explore games you can add to your library.",
            None,
        )
    }
}

impl Render for SearchView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let view = cx.entity();
        let query_empty = self.query_input.read(cx).value().trim().is_empty();
        let can_clear = !query_empty || self.results.is_some() || self.active_tag_id.is_some();

        div()
            .id("discover-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(18.0))
            .child(header::render_header(
                &self.query_input,
                self.results_loading,
                self.active_tag_id.is_some(),
                can_clear,
                &view,
                &theme,
            ))
            .children(header::render_tags(
                self.tags.as_ref(),
                self.tags_loading,
                self.active_tag_id.as_deref(),
                &view,
                &theme,
            ))
            .child(self.render_body(&view, &theme, cx))
    }
}

fn has_active_metadata_provider(state: &LauncherState) -> bool {
    state.extensions.as_ref().is_some_and(|overview| {
        overview.extensions.iter().any(|ext| {
            ext.enabled
                && ext.problem.is_none()
                && ext.provides.iter().any(|cap| cap.starts_with("metadata:"))
        })
    })
}
