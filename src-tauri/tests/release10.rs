use nexus::{
    lcu::State,
    progress::{self, Live},
    storage::Store,
};
use serde_json::json;

fn state() -> State {
    State {
        search: None,
        revision: 0,
        paused: false,
        notices: tokio::sync::mpsc::channel(8).0,
        config: Default::default(),
        status: Default::default(),
        db: Store::open(":memory:".as_ref()).unwrap(),
        progress: Default::default(),
    }
}
#[test]
fn dashboard_skips_unchanged_reports_and_events() {
    let s = state();
    for i in 0..100 {
        s.db.log(&format!("Evento {i}")).unwrap();
    }
    let first = s.snapshot(None, None, None, true).unwrap();
    assert_eq!(first["logs"].as_array().unwrap().len(), 100);
    let idle = s.snapshot(Some(0), Some(0), Some(100), true).unwrap();
    assert!(idle["logs"].is_null() && idle["progress"].is_null() && idle["config"].is_null());
    println!(
        "snapshot inicial {} bytes, repetido {} bytes",
        first.to_string().len(),
        idle.to_string().len()
    );
    assert!(idle.to_string().len() * 3 < first.to_string().len());
    s.db.log("Novo evento").unwrap();
    let other = s.snapshot(Some(0), Some(0), Some(100), false).unwrap();
    assert!(other["logs"].is_null() && other["logId"].is_null());
    let dashboard = s.snapshot(Some(0), Some(0), Some(100), true).unwrap();
    assert_eq!(dashboard["logs"][0][1], "Novo evento");
}
#[test]
fn live_updates_are_independent_and_switches_clear_old_data() {
    let mut s = state();
    let p = progress::build(
        &json!({"puuid":"private","gameName":"Demo"}),
        &json!({}),
        None,
    )
    .unwrap();
    s.replace_progress(p);
    s.config.profile_id = 3;
    let profile = s.snapshot(Some(0), Some(0), None, false).unwrap();
    assert_eq!(profile["config"]["profile_id"], 3);
    assert_eq!(profile["progress"]["name"], "Demo");
    assert!(!profile.to_string().contains("private"));
    s.progress.live = Some(Live {
        champion: "Ahri".into(),
        seconds: 70,
        level: None,
        gold: None,
        cs: None,
        vision: None,
        kda: None,
    });
    let update = s.snapshot(Some(1), Some(3), None, false).unwrap();
    assert!(update["progress"].is_null());
    assert_eq!(update["live"]["seconds"], 70);
    s.replace_progress(Default::default());
    let offline = s.snapshot(Some(1), Some(3), None, false).unwrap();
    assert_eq!(offline["progress"]["name"], "");
    assert!(offline["live"].is_null());
}
