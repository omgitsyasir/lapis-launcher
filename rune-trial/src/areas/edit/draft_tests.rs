use lapis_domain::{CanonicalId, GameEntity};

use super::*;

fn game() -> GameEntity {
    let mut game = GameEntity::new(CanonicalId::steam(1), "Elden");
    game.metadata.developers = vec!["FromSoftware, Inc.".into()];
    game.metadata.genres = vec!["Action".into(), "RPG".into()];
    game.metadata.description = Some("From the store".into());
    game
}

fn save(game: &GameEntity, change: impl Fn(&mut Draft)) -> Result<Change, Refused> {
    let base = Draft::of(game);
    let mut now = base.clone();
    change(&mut now);
    let follow = BTreeSet::new();
    Edit {
        base: &base,
        now: &now,
        follow: &follow,
    }
    .over(game)
}

fn set(draft: &mut Draft, field: Field, text: &str) {
    draft.texts[field as usize] = text.into();
}

#[test]
fn an_untouched_form_changes_nothing() {
    let mut game = game();
    game.user.tags = Some(Vec::new());
    game.user.description = Some("Mine".into());
    let change = save(&game, |_| {}).unwrap();
    assert_eq!(change.title, None);
    assert_eq!(
        format!("{:?}", change.details),
        format!("{:?}", user_details_input(&game))
    );
}

#[test]
fn a_name_with_a_comma_stays_one_name() {
    let change = save(&game(), |d| {
        set(d, Field::Developers, "FromSoftware, Inc.; Another");
        set(d, Field::Genres, "Action, Soulslike");
    });
    let details = change.unwrap().details;
    assert_eq!(
        details.developers.unwrap(),
        ["FromSoftware, Inc.", "Another"]
    );
    assert_eq!(details.genres.unwrap(), ["Action", "Soulslike"]);
}

#[test]
fn a_blank_list_is_empty_and_a_blank_text_follows_the_store() {
    let mut game = game();
    game.user.description = Some("Mine".into());
    let details = save(&game, |d| {
        set(d, Field::Genres, "");
        set(d, Field::Description, " ");
    })
    .unwrap()
    .details;
    assert_eq!(details.genres, Some(Vec::new()));
    assert_eq!(details.description, None);
}

#[test]
fn a_field_put_back_follows_the_store_even_when_the_words_match() {
    let mut game = game();
    game.user.description = Some("From the store".into());
    let base = Draft::of(&game);
    let follow = BTreeSet::from([Field::Description]);
    let edit = Edit {
        base: &base,
        now: &base,
        follow: &follow,
    };
    assert_eq!(edit.over(&game).unwrap().details.description, None);
}

#[test]
fn what_changed_elsewhere_since_the_form_was_filled_is_kept() {
    let old = game();
    let base = Draft::of(&old);
    let mut now = base.clone();
    set(&mut now, Field::Title, "Elden Ring");
    let mut newest = old.clone();
    newest.user.tags = Some(vec!["Hard".into()]);
    newest.user.hidden = true;
    let follow = BTreeSet::new();
    let edit = Edit {
        base: &base,
        now: &now,
        follow: &follow,
    };
    let change = edit.over(&newest).unwrap();
    assert_eq!(change.title.as_deref(), Some("Elden Ring"));
    assert_eq!(change.details.tags, Some(vec!["Hard".into()]));
    assert!(change.details.hidden);
}

#[test]
fn what_cannot_be_read_names_its_field() {
    let bad = |field, text: &str| save(&game(), |d| set(d, field, text)).unwrap_err();
    for (field, text) in [
        (Field::Title, " "),
        (Field::Released, "16/05/2024"),
        (Field::Hours, "lots"),
        (Field::Hours, "-1"),
        (Field::Plays, "1.5"),
        (Field::LastPlayed, "2999-01-01"),
    ] {
        assert!(
            matches!(bad(field, text), Refused::Field(at, _) if at == field),
            "{text}"
        );
    }
    let half = save(&game(), |d| {
        d.links.push(GameLink {
            label: "Wiki".into(),
            url: String::new(),
        });
    });
    assert!(matches!(half, Err(Refused::Link(0, _))));
    let script = save(&game(), |d| {
        d.links.push(GameLink {
            label: "Wiki".into(),
            url: "javascript:x".into(),
        });
    });
    assert!(matches!(script, Err(Refused::Link(0, _))));
}

#[test]
fn numbers_and_dates_are_read() {
    let details = save(&game(), |d| {
        set(d, Field::Hours, "12,5");
        set(d, Field::Released, "2024-05-16");
        set(d, Field::LastPlayed, "2024-05-16 21:30");
        d.links = vec![
            GameLink {
                label: String::new(),
                url: String::new(),
            },
            GameLink {
                label: " Wiki ".into(),
                url: "https://example.test".into(),
            },
        ];
    })
    .unwrap()
    .details;
    assert_eq!(details.playtime_seconds_override, Some(45_000));
    assert_eq!(details.released_on.unwrap().to_string(), "2024-05-16");
    assert_eq!(
        minute(details.last_played_override.unwrap()),
        "2024-05-16 21:30"
    );
    assert_eq!(details.links.len(), 1);
    assert_eq!(details.links[0].label, "Wiki");
}
