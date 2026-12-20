use nexus::{
    overlay::{slot, Options, WIDGETS},
    progress::build,
    storage::Store,
};
use serde_json::json;
#[test]
fn old_settings_keep_their_panel() {
    let o: Options =
        serde_json::from_value(json!({"widgets":["session","rank"],"width":300})).unwrap();
    assert_eq!(
        o.panels(),
        vec![(
            "progress".to_owned(),
            vec!["rank".to_owned(), "session".to_owned()]
        )]
    );
    assert_eq!((o.daily_wins, o.daily_lp, o.period), (3, 50, 7));
    assert_eq!(o.width, 300)
}
#[test]
fn separate_windows_only_for_visible_widgets() {
    let mut o = Options::default();
    o.detached = o.widgets.clone();
    assert_eq!(o.panels().len(), WIDGETS.len());
    for (i, (name, ids)) in o.panels().iter().enumerate() {
        assert_eq!(slot(name), Some(i + 2));
        assert_eq!(ids.len(), 1);
    }
    o.widgets = vec!["daily".into(), "unknown".into(), "daily".into()];
    assert_eq!(o.panels().len(), 1);
    assert_eq!(slot("widget-unknown"), None);
    assert_eq!(slot("main"), None)
}
#[test]
fn independent_coordinates_coexist_with_original_window() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    db.move_overlay(22, 33).unwrap();
    db.move_widget(2, -1200, 500).unwrap();
    db.move_widget(10, 450, 31).unwrap();
    assert_eq!(db.widget_position(2).unwrap(), Some((-1200, 500)));
    assert_eq!(db.widget_position(10).unwrap(), Some((450, 31)));
    assert_eq!(db.overlay_position().unwrap(), Some((22, 33)));
    db.restore_widgets(&[None, Some((34, 42))]).unwrap();
    assert_eq!(db.overlay_position().unwrap(), None);
    assert_eq!(db.widget_position(2).unwrap(), Some((34, 42)));
    assert_eq!(db.widget_position(10).unwrap(), None);
}
#[test]
fn chart_uses_only_ladder_readings_and_protects_streamer() {
    let mut o = Options::default();
    o.streamer = true;
    let mut p = build(
        &json!({"puuid":"account-private","gameName":"nick-private"}),
        &json!({}),
        Some(&[]),
    )
    .unwrap();
    p.queues[0].series = vec![(100, 1200), (200, 1230)];
    let payload = o.payload(&p);
    assert_eq!(
        payload["queues"][0]["series"],
        json!([[100, 1200], [200, 1230]])
    );
    assert!(!payload.to_string().contains("private"));
    o.widgets = vec!["rank".into()];
    assert_eq!(o.payload(&p)["queues"][0]["series"], json!([]))
}
