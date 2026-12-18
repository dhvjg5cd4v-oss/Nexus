use nexus::{
    overlay::{Mode::*, Options, Visibility},
    progress::Progress,
    storage::Store,
    Config,
};

#[test]
fn phase_rules_and_manual_override() {
    let mut r = Visibility::default();
    assert!(!r.update(Manual, "Lobby", true, false));
    assert!(r.update(Manual, "Lobby", true, true));
    assert!(r.update(Manual, "ChampSelect", true, false));
    assert!(r.update(Selection, "ChampSelect", true, false));
    assert!(!r.update(Selection, "InProgress", true, false));
    assert!(r.update(Game, "GameStart", true, false));
    assert!(!r.update(Game, "InProgress", true, true));
    assert!(!r.update(Game, "Reconnect", true, false));
    assert!(!r.update(Game, "Lobby", true, false));
    assert!(r.update(Game, "InProgress", true, false));
    assert!(!r.update(Outside, "InProgress", true, false));
    assert!(r.update(Outside, "EndOfGame", true, false));
    assert!(!r.update(Outside, "", false, false));
    assert!(r.update(Always, "", false, false));
}
#[test]
fn streamer_filters_before_ipc() {
    let mut o = Options::default();
    let p = Progress {
        name: "Secret#TAG".into(),
        icon: Some(83),
        account: "private".into(),
        ..Default::default()
    };
    assert_eq!(o.payload(&p)["icon"], 83);
    o.streamer = true;
    let v = o.payload(&p);
    assert_eq!(v["name"], "Jogador");
    assert!(v["icon"].is_null());
    assert!(!v.to_string().contains("Secret"));
    assert!(!v.to_string().contains("private"));
    o.alias = " Duo ".into();
    assert_eq!(o.payload(&p)["name"], "Duo");
}
#[test]
fn settings_and_negative_monitor_coordinates() {
    let db = Store::open(std::path::Path::new(":memory:")).unwrap();
    let mut config: Config = serde_json::from_str(r#"{"roles":{"top":[1]}}"#).unwrap();
    assert_eq!(config.overlay.mode, Manual);
    assert!(config.overlay.movable());
    config.overlay.locked = true;
    assert!(!config.overlay.movable());
    config.overlay.locked = false;
    config.overlay.passthrough = true;
    assert!(!config.overlay.movable());
    db.save(&config).unwrap();
    assert_eq!(db.overlay_position().unwrap(), None);
    db.move_overlay(-440, 202).unwrap();
    assert_eq!(db.overlay_position().unwrap(), Some((-440, 202)));
    assert!(db.load().unwrap() == config);
}
