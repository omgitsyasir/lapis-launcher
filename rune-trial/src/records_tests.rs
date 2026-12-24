use super::*;

fn library() -> Connection {
    let con = Connection::open_in_memory().unwrap();
    con.execute_batch(
        r#"CREATE TABLE achievements (game_id TEXT, api_name TEXT, position INTEGER, document TEXT);
           CREATE TABLE achievement_unlocks (game_id TEXT, api_name TEXT, device TEXT,
                unlocked_at TEXT, "current" INTEGER, "max" INTEGER);
           INSERT INTO achievements VALUES
             ('g', 'a', 0, '{"name":"Common","globalPercent":80.0}'),
             ('g', 'b', 1, '{"name":"Rare","globalPercent":2.0}'),
             ('g', 'c', 2, '{"name":"Secret","hidden":true}'),
             ('other', 'a', 0, '{"name":"Elsewhere"}');
           INSERT INTO achievement_unlocks VALUES
             ('g', 'b', 'pc', '2026-03-02T10:00:00+00:00', NULL, NULL),
             ('g', 'b', 'deck', '2026-03-01T10:00:00+00:00', NULL, NULL),
             ('g', 'c', 'pc', NULL, 3, 10),
             ('g', 'c', 'deck', NULL, 5, 10);"#,
    )
    .unwrap();
    con
}

#[test]
fn unlocks_of_every_device_count_once() {
    let list = achievements(&library(), "g").unwrap();
    let names: Vec<&str> = list.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["Rare", "Common", "Secret"]);
    assert!(list[0].unlocked && !list[1].unlocked && !list[2].unlocked);
    // The first of the two reports.
    assert!(
        list[0]
            .unlocked_at
            .as_deref()
            .is_some_and(|at| at < "2026-03-02")
    );
    assert_eq!(list[2].steps, Some((5, 10)));
}
