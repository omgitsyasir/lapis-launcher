use lapis_domain::{CanonicalId, ScreenshotOverride};

use super::*;
use crate::logic::user_details::user_details_input;

fn own(paths: &[&str]) -> GameEntity {
    let mut game = GameEntity::new(CanonicalId::steam(1), "Game");
    let shot = |path: &&str| ScreenshotOverride {
        full: MediaOverride::Local {
            path: (*path).into(),
            size_bytes: None,
        },
        thumb: None,
    };
    game.user.screenshots = Some(paths.iter().map(shot).collect());
    game
}

#[test]
fn untouched_lists_are_sent_back_as_they_were() {
    let game = own(&["a/user/1.png"]);
    let mut details = user_details_input(&game);
    put(&mut details, &List::Untouched, &List::Untouched);
    assert_eq!(
        format!("{details:?}"),
        format!("{:?}", user_details_input(&game))
    );
}

#[test]
fn a_reordered_list_keeps_every_file() {
    let game = own(&["a/user/1.png", "a/user/2.png"]);
    let mut list = shots(&game);
    shift(&mut list, 0, true);
    shift(&mut list, 1, true);
    shift(&mut list, 0, false);
    let list = List::Own(list);
    assert_eq!(dropped(&game, &list, &List::Untouched), 0);
    let mut details = user_details_input(&game);
    put(&mut details, &list, &List::Untouched);
    let first = &details.screenshots.unwrap()[0].full;
    assert_eq!(
        *first,
        MediaOverrideInput::Stored {
            path: "a/user/2.png".into()
        }
    );
}

#[test]
fn removed_files_are_counted_before_they_go() {
    let game = own(&["a/user/1.png", "a/user/2.png"]);
    let mut list = shots(&game);
    list.remove(0);
    assert_eq!(dropped(&game, &List::Own(list), &List::Untouched), 1);
    assert_eq!(dropped(&game, &List::Store, &List::Untouched), 2);
}

#[test]
fn a_trailer_needs_a_web_stream() {
    assert!(clip("Launch", "", "", " ", "").is_err());
    assert!(clip("Launch", "", "C:/film.mp4", "", "").is_err());
    let made = clip(" Launch ", "", "", "", "https://example.test/a.m3u8").unwrap();
    assert_eq!(made.input.name.as_deref(), Some("Launch"));
    assert_eq!(made.input.poster, None);
}

#[test]
fn a_change_after_going_back_to_the_store_starts_from_the_store() {
    let mut list = List::<u8>::Store;
    list.edit(vec![1, 2], |l| l.push(3));
    list.edit(vec![9], |l| l.push(4));
    assert!(matches!(list, List::Own(l) if l == [1, 2, 3, 4]));
}
