use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

use super::*;
use crate::engine::Engine;

fn mock_state() -> State {
    let mut s = State {
        games: crate::data::mock_games().unwrap(),
        ..State::default()
    };
    // Frozen, so that no test writes the player's own preferences.
    s.prefs.frozen = true;
    s.prefs.hud = false;
    s.live.engine = Some(Engine::mock(Arc::new(|| {})).unwrap());
    s
}

fn until(s: &mut State, done: impl Fn(&State) -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        s.take_news();
        if done(s) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

/// What a backend call answers, read past everything the page keeps.
fn asked<T, F>(
    s: &mut State,
    work: impl FnOnce(lapis_launcher_core::Backend) -> F + Send + 'static,
) -> T
where
    T: Send + 'static,
    F: Future<Output = Result<T, lapis_engine::EngineError>> + Send,
{
    let (send, answer) = std::sync::mpsc::channel();
    s.ask(work, move |_, result| send.send(result).unwrap());
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        s.take_news();
        if let Ok(result) = answer.try_recv() {
            return result.unwrap();
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the mock engine did not answer");
}

fn stored(s: &mut State) -> Value {
    asked(
        s,
        |b| async move { b.extension_config(EXTENSION.into()).await },
    )
    .value
}

fn store(s: &mut State, value: Value) {
    asked(s, |b| async move {
        b.set_extension_config(EXTENSION.into(), value).await
    });
}

fn opened_settings(value: Value) -> State {
    let mut s = mock_state();
    store(&mut s, value);
    enter(&mut s);
    assert!(until(&mut s, |s| s.areas.discord.all.loaded));
    s
}

fn quiet(s: &State) -> bool {
    !s.areas.discord.all.saving && !s.areas.discord.own.saving
}

fn real_game(s: &State) -> usize {
    let real = |g: &crate::data::Game| uuid::Uuid::parse_str(g.record()).is_ok();
    s.games.iter().position(real).unwrap()
}

fn own_stored(s: &mut State, game: usize) -> Map<String, Value> {
    let id = uuid::Uuid::parse_str(s.games[game].record()).unwrap();
    asked(s, move |b| async move {
        b.game_extension_settings(id, EXTENSION.into()).await
    })
}

#[test]
fn a_choice_is_saved_and_unknown_keys_stay() {
    let mut s = opened_settings(json!({"fromTheFuture": [1], "privacy": "full"}));
    keep::set(&mut s, Scope::All, "privacy", json!("gameOnly"));
    assert!(until(&mut s, quiet));
    let now = stored(&mut s);
    assert_eq!(now, json!({"fromTheFuture": [1], "privacy": "gameOnly"}));
}

#[test]
fn changes_during_a_save_all_arrive() {
    let mut s = opened_settings(json!({}));
    keep::set(&mut s, Scope::All, "privacy", json!("generic"));
    keep::set(&mut s, Scope::All, "timer", json!("none"));
    keep::set(&mut s, Scope::All, "party", json!(false));
    assert!(s.areas.discord.all.saving);
    assert!(until(&mut s, quiet));
    let now = stored(&mut s);
    assert_eq!(now["privacy"], "generic");
    assert_eq!(now["timer"], "none");
    assert_eq!(now["party"], false);
}

#[test]
fn a_typed_text_shows_at_once_but_waits_to_be_saved() {
    let mut s = opened_settings(json!({"line1": {"preset": "custom", "template": "a b"}}));
    s.areas.discord.preview.pick = "hollow-knight".into();
    s.form.set("discord.all.line1", "Hi {title}");
    preview::refresh(&mut s, Scope::All);
    let out = &s.areas.discord.preview.out;
    assert_eq!(out.details.as_deref(), Some("Hi Hollow Knight"));
    assert_eq!(s.areas.discord.all.typed, ["line1"]);
    // Another choice does not take the unfinished text along.
    keep::set(&mut s, Scope::All, "party", json!(false));
    assert!(until(&mut s, quiet));
    assert_eq!(stored(&mut s)["line1"]["template"], "a b");
    assert_eq!(s.form.get("discord.all.line1"), "Hi {title}");
    typed::save(&mut s, Scope::All, "line1");
    assert!(until(&mut s, quiet));
    assert_eq!(stored(&mut s)["line1"]["template"], "Hi {title}");
    assert!(s.areas.discord.all.typed.is_empty());
}

#[test]
fn a_bad_text_is_explained_and_not_saved() {
    let mut s = opened_settings(json!({}));
    s.form.set("discord.all.idleHideMinutes", "2000");
    preview::refresh(&mut s, Scope::All);
    assert!(s.areas.discord.all.wrong.contains_key("idleHideMinutes"));
    typed::save(&mut s, Scope::All, "idleHideMinutes");
    assert!(quiet(&s));
    assert_eq!(stored(&mut s), json!({}));
}

#[test]
fn a_refused_save_goes_back_and_keeps_the_typed_text() {
    let mut s = opened_settings(json!({"line1": {"preset": "custom", "template": "old"}}));
    // The engine does not know this game, so it refuses its settings.
    s.areas.discord.game = Some(uuid::Uuid::nil().to_string());
    s.areas.discord.own.loaded = true;
    s.areas.discord.preview.scope = Scope::Game;
    s.form.set("discord.game.line1", "new words");
    typed::save(&mut s, Scope::Game, "line1");
    assert!(until(&mut s, quiet));
    assert!(s.areas.discord.own.now.is_empty());
    assert_eq!(s.form.get("discord.game.line1"), "new words");
    assert!(s.live.notice.as_ref().is_some_and(|n| n.bad));
}

#[test]
fn a_game_overrides_follows_again_and_keeps_what_is_unknown() {
    let mut s = opened_settings(json!({"privacy": "gameOnly"}));
    assert!(until(&mut s, |s| !s.entities.is_empty()));
    let game = real_game(&s);
    let id = uuid::Uuid::parse_str(s.games[game].record()).unwrap();
    let own = json!({"later": 1, "timer": "none"});
    let own = own.as_object().cloned().unwrap();
    asked(&mut s, move |b| async move {
        b.set_game_extension_settings(id, EXTENSION.into(), own)
            .await
    });
    enter_game(&mut s, game);
    assert!(until(&mut s, |s| s.areas.discord.own.loaded));
    assert_eq!(s.areas.discord.own.shown["privacy"], "gameOnly");
    assert_eq!(s.areas.discord.own.shown["timer"], "none");
    assert_eq!(s.areas.discord.preview.out.privacy, "gameOnly");

    keep::set(&mut s, Scope::Game, "privacy", json!("off"));
    assert!(s.areas.discord.preview.out.hidden_reason.is_some());
    assert!(until(&mut s, quiet));
    assert_eq!(own_stored(&mut s, game)["privacy"], "off");
    assert_eq!(stored(&mut s)["privacy"], "gameOnly");

    keep::follow(&mut s, "privacy");
    assert!(until(&mut s, quiet));
    assert!(!own_stored(&mut s, game).contains_key("privacy"));

    game_tab::follow_all(&mut s);
    assert!(until(&mut s, quiet));
    let left = Value::Object(own_stored(&mut s, game));
    assert_eq!(left, json!({"later": 1}));
}

#[test]
fn links_wait_until_they_are_whole() {
    let mut s = opened_settings(json!({"buttons": [{"kind": "store"}]}));
    s.areas.discord.all.links[1] = "custom".into();
    s.form.set("discord.all.link1.label", "Mine");
    preview::refresh(&mut s, Scope::All);
    assert!(s.areas.discord.all.wrong.contains_key("buttons"));
    s.form.set("discord.all.link1.url", "https://example.com");
    typed::save(&mut s, Scope::All, "buttons");
    assert!(until(&mut s, quiet));
    let mine = json!({"kind": "custom", "label": "Mine", "url": "https://example.com"});
    assert_eq!(stored(&mut s)["buttons"], json!([{"kind": "store"}, mine]));
}

#[test]
fn rules_refuse_doubles_and_can_be_removed() {
    let mut s = opened_settings(json!({}));
    for (name, count) in [("Horror", 1), ("horror", 1), ("Indie", 2)] {
        s.form.set("discord.rule", name);
        rules::add(&mut s);
        assert!(until(&mut s, quiet));
        let rules = stored(&mut s)["rules"].as_array().map(Vec::len);
        assert_eq!(rules, Some(count), "{name}");
    }
    rules::remove(&mut s, 0);
    assert!(until(&mut s, quiet));
    assert_eq!(stored(&mut s)["rules"][0]["value"], "Indie");
}

#[test]
fn looks_and_profiles_change_the_settings() {
    let mut s = opened_settings(json!({"line1": {"preset": "title"}}));
    profiles::keep_named(&mut s, "Mine");
    profiles::wear_template(&mut s, "privacy-first");
    assert!(until(&mut s, quiet));
    assert_eq!(stored(&mut s)["privacy"], "generic");
    assert_eq!(s.form.get("discord.all.idleHideMinutes"), "5");
    profiles::wear_profile(&mut s, "mine");
    assert!(until(&mut s, quiet));
    let now = stored(&mut s);
    assert_eq!(now["privacy"], "full");
    assert_eq!(now["line1"]["preset"], "title");
    profiles::wear_builtin(&mut s, "streaming");
    assert_eq!(s.ui.active_presence_profile.as_deref(), Some("Streaming"));
}

#[test]
fn a_reset_brings_back_the_defaults_and_leaves_the_unknown() {
    let mut s = opened_settings(json!({"privacy": "off", "later": 1}));
    options::reset(&mut s);
    assert!(until(&mut s, quiet));
    let now = stored(&mut s);
    assert_eq!(now["privacy"], "full");
    assert_eq!(now["browsing"], true);
    assert_eq!(now["later"], 1);
}

#[test]
fn the_application_id_is_checked_saved_and_cleared() {
    let mut s = opened_settings(json!({}));
    s.form.set("discord.app", "123");
    connection::save_id(&mut s);
    assert!(s.areas.discord.app_id_wrong.is_some());
    s.form.set("discord.app", " 123456789012345678 ");
    connection::save_id(&mut s);
    assert!(until(&mut s, |s| !s.areas.discord.app_id_busy));
    let id = asked(&mut s, |b| async move { b.get_discord_app_id().await });
    assert_eq!(id.as_deref(), Some("123456789012345678"));
    s.form.set("discord.app", "");
    connection::save_id(&mut s);
    assert!(until(&mut s, |s| !s.areas.discord.app_id_busy));
    let id = asked(&mut s, |b| async move { b.get_discord_app_id().await });
    assert_eq!(id, None);
}

#[test]
fn the_status_is_kept_with_its_history() {
    let mut s = opened_settings(json!({}));
    assert!(until(&mut s, |s| s.areas.discord.status.is_some()));
    assert_eq!(s.areas.discord.history.len(), 1);
    assert!(status::health(&s).is_some());
    assert!(diagnostics::report(&s).contains("Recent status transitions"));
}

#[test]
fn the_engine_hears_whether_the_window_shows() {
    let mut s = mock_state();
    s.prefs.frozen = false;
    let told = |s: &State| s.areas.discord.window.told();
    window::tell(&mut s, false);
    assert_eq!(told(&s), Some(true));
    let mut tx = rune::Tx::default();
    window_seen(&mut s, false, &mut tx);
    assert_eq!(told(&s), Some(false));
    // Covered by other windows is not away.
    window::tell(&mut s, true);
    assert_eq!(told(&s), Some(true));
    window_closed(&mut s, &mut tx);
    window::tell(&mut s, true);
    assert_eq!(told(&s), Some(false));
    window_seen(&mut s, true, &mut tx);
    assert_eq!(told(&s), Some(true));
}

#[test]
fn a_headless_render_tells_the_engine_nothing() {
    let mut s = mock_state();
    opened(&mut s);
    assert_eq!(s.areas.discord.window.told(), None);
}

#[test]
fn browsing_is_offered_only_to_untouched_settings() {
    let map = |value: Value| value.as_object().cloned().unwrap();
    assert!(first_run::untouched(&map(
        json!({"browsing": false, "privacy": "full"})
    )));
    assert!(!first_run::untouched(&map(
        json!({"browsing": false, "privacy": "off"})
    )));
}

#[test]
fn only_unlocked_achievements_count() {
    let con = rusqlite::Connection::open_in_memory().unwrap();
    con.execute_batch(
        "CREATE TABLE achievements (game_id TEXT, api_name TEXT);
         CREATE TABLE achievement_unlocks (game_id TEXT, api_name TEXT, device TEXT, unlocked_at TEXT);
         INSERT INTO achievements VALUES ('g','a'),('g','b'),('g','c'),('other','a');
         INSERT INTO achievement_unlocks VALUES
            ('g','a','pc','2026-01-01'),('g','a','deck','2026-01-02'),('g','b','pc',NULL);",
    )
    .unwrap();
    assert_eq!(recent::count(&con, "g").unwrap(), (1, 3));
}
