use nexus::{
    automation::{Engine, Kind},
    loadout::{self, Profile, Slot, Tracker},
    storage::Store,
    Config,
};
use serde_json::json;
use std::time::{Duration, Instant};

#[test]
fn delays_follow_game_turn_and_action_not_poll_count() {
    let c = Config {
        pick_delay: 1500,
        ban_delay: 800,
        ..Default::default()
    };
    let mut e = Engine::default();
    let t = Instant::now();
    assert!(e.turn_ready(&c, 1, 1, Kind::Hover, t));
    assert!(!e.turn_ready(&c, 1, 2, Kind::Ban, t));
    assert!(e.turn_ready(&c, 1, 2, Kind::Ban, t + Duration::from_millis(800)));
    assert!(!e.turn_ready(&c, 1, 1, Kind::Pick, t + Duration::from_millis(800)));
    assert!(!e.turn_ready(&c, 1, 1, Kind::Pick, t + Duration::from_millis(2299)));
    assert!(e.turn_ready(&c, 1, 1, Kind::Pick, t + Duration::from_millis(2300)));
    assert!(!e.turn_ready(&c, 2, 1, Kind::Pick, t + Duration::from_millis(2300)));
}
#[test]
fn profile_requires_local_confirmation_and_matching_role() {
    let mut c = Config::default();
    c.roles.insert("middle".into(), vec![103]);
    c.profiles.insert("middle/103".into(), Profile::default());
    let mut s = json!({"gameId":8,"timer":{"phase":"BAN_PICK"},"localPlayerCellId":1,"myTeam":[{"cellId":1,"championId":103,"assignedPosition":"middle"}],"actions":[[{"completed":false,"actorCellId":1,"type":"pick","championId":103}]]});
    assert!(loadout::locked(&c, &s).is_none());
    s["actions"][0][0]["completed"] = json!(true);
    assert!(loadout::locked(&c, &s).is_some());
    s["actions"][0][0]["actorCellId"] = json!(2);
    assert!(loadout::locked(&c, &s).is_none());
    s["actions"][0][0]["actorCellId"] = json!(1);
    s["myTeam"][0]["assignedPosition"] = json!("top");
    assert!(loadout::locked(&c, &s).is_none());
}
#[test]
fn pages_exclude_invalid_and_temporary() {
    let pages = loadout::pages(
        &json!([{"id":1,"name":"Mid","isValid":true,"isTemporary":false},{"id":2,"name":"Tmp","isTemporary":true,"isValid":true},{"id":3,"name":"Bad","isValid":false}]),
    );
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].name, "Mid");
}
#[test]
fn spells_and_repeated_events() {
    let inv = json!({"spells":[4,11,14]});
    assert!(loadout::valid_spells([4, 14], "middle", &inv));
    assert!(!loadout::valid_spells([4, 4], "middle", &inv));
    assert!(!loadout::valid_spells([4, 7], "middle", &inv));
    assert!(!loadout::valid_spells([4, 14], "jungle", &inv));
    assert!(loadout::valid_spells([11, 4], "jungle", &inv));
    let mut t = Tracker::default();
    assert!(t.claim(1, 103, Slot::Runes));
    assert!(!t.claim(1, 103, Slot::Runes));
    assert!(t.claim(1, 103, Slot::Spells));
    assert!(!t.claim(1, 103, Slot::Spells));
    assert!(t.claim(2, 103, Slot::Runes));
}
#[test]
fn settings_and_chart_migrate_without_inventing_dates() {
    let path = std::env::temp_dir().join(format!(
        "nexus04-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch(
        r#"CREATE TABLE ladder(id INTEGER PRIMARY KEY, account TEXT, queue INTEGER, points INTEGER);
 INSERT INTO ladder VALUES(1,'a',420,52),(2,'a',420,65);
 CREATE TABLE settings(id INTEGER PRIMARY KEY,data TEXT);
 INSERT INTO settings VALUES(1,'{"auto_pick":true,"roles":{"middle":[103]}}');"#,
    )
    .unwrap();
    drop(db);
    let db = Store::open(&path).unwrap();
    let mut c = db.load().unwrap();
    assert!(c.auto_pick && !c.auto_spells && !c.auto_runes);
    c.pick_delay = 500;
    c.profiles.insert(
        "middle/103".into(),
        Profile {
            page: None,
            spells: Some([4, 14]),
        },
    );
    db.save(&c).unwrap();
    assert!(db.load().unwrap() == c);
    assert_eq!(db.changes("a", 420, 65).unwrap(), vec![13]);
    assert_eq!(db.series("a", 420).unwrap().len(), 1);
    db.changes("a", 420, 85).unwrap();
    assert_eq!(db.series("a", 420).unwrap().len(), 2);
    assert!(db.series("a", 440).unwrap().is_empty());
    assert!(db.series("b", 420).unwrap().is_empty());
    drop(db);
    std::fs::remove_file(path).unwrap();
}
