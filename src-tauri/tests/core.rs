use nexus::{automation::Engine, storage::Store, Config};
use serde_json::json;
use std::time::{Duration, Instant};
#[test]
fn ready_once() {
    let mut e = Engine::default();
    let t = Instant::now();
    let mut c = Config::default();
    assert!(!e.accept(&c, "ReadyCheck", true, t));
    c.accept = true;
    c.delay = 500;
    assert!(!e.accept(&c, "ReadyCheck", true, t));
    let later = t + Duration::from_secs(1);
    assert!(e.accept(&c, "ReadyCheck", true, later));
    assert!(!e.accept(&c, "ReadyCheck", true, later));
}
#[test]
fn persistence() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    let mut c = db.load().unwrap();
    c.bans.insert("middle".into(), vec![103]);
    c.auto_ban = true;
    db.save(&c).unwrap();
    assert!(db.load().unwrap() == c);
    db.log("online").unwrap();
    assert_eq!(db.recent().unwrap()[0].1, "online");
}
#[test]
fn log_limit() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    for i in 0..310 {
        db.log(&i.to_string()).unwrap()
    }
    let recent = db.recent().unwrap();
    assert_eq!(recent.len(), 100);
    assert_eq!(recent[0].1, "309");
}

#[test]
fn monitor_can_run_on_tokio_workers() {
    use nexus::lcu::{monitor, State};
    use std::sync::{Arc, Mutex};
    fn assert_send<T: Send + 'static>(_: T) {}
    assert_send(monitor(Arc::new(Mutex::new(State {
        search: None,
        revision: 0,
        notices: tokio::sync::mpsc::channel(8).0,
        paused: false,
        db: Store::open(":memory:".as_ref()).unwrap(),
        config: Config::default(),
        status: Default::default(),
        progress: Default::default(),
    }))));
}

fn fixture() -> (Config, serde_json::Value) {
    let mut c = Config {
        pre_pick: true,
        auto_pick: true,
        auto_ban: true,
        ..Default::default()
    };
    c.roles.insert("middle".into(), vec![103, 99]);
    c.bans.insert("middle".into(), vec![22, 50, 11]);
    (
        c,
        json!({"gameId":4,"timer":{"phase":"BAN_PICK"},"localPlayerCellId":2,
"myTeam":[{"cellId":2,"assignedPosition":"middle","championId":0,"championPickIntent":0},{"cellId":3,"championId":0,"championPickIntent":22}],
"actions":[[{"type":"pick","actorCellId":2,"completed":false,"isInProgress":true,"championId":0,"id":1}]]}),
    )
}
#[test]
fn hover_then_pick_with_fallback() {
    let (c, mut s) = fixture();
    let mut e = Engine::default();
    s["timer"]["phase"] = json!("PLANNING");
    s["actions"][0][0]["isInProgress"] = json!(false);
    assert_eq!(
        e.draft(&c, &s, &[99, 103]).unwrap().1,
        json!({"championId":103,"completed":false})
    );
    assert!(e.draft(&c, &s, &[103]).is_none());
    s["timer"]["phase"] = json!("BAN_PICK");
    s["myTeam"][0]["championPickIntent"] = json!(103);
    s["actions"][0][0]["championId"] = json!(103);
    assert!(e.draft(&c, &s, &[99]).is_none());
    s["actions"][0][0]["isInProgress"] = json!(true);
    assert_eq!(
        e.draft(&c, &s, &[99]).unwrap().1,
        json!({"championId":99,"completed":true})
    );
    assert!(e.draft(&c, &s, &[99]).is_none());
}
#[test]
fn ban_skips_ally_and_unavailable() {
    let (c, mut s) = fixture();
    let mut e = Engine::default();
    s["actions"][0][0]["type"] = json!("ban");
    assert!(e.draft(&c, &s, &[22]).is_none());
    assert_eq!(
        e.draft(&c, &s, &[22, 11]).unwrap().1,
        json!({"championId":11,"completed":true})
    );
    assert!(e.draft(&c, &s, &[11]).is_none());
    s["gameId"] = json!(5);
    assert!(e.draft(&c, &s, &[50]).is_some());
}
#[test]
fn manual_or_incomplete() {
    let (c, s) = fixture();
    for patch in [
        json!({"championId":99}),
        json!({"actorCellId":3}),
        json!({"completed":true}),
        json!({"isInProgress":null}),
    ] {
        let mut v = s.clone();
        v["actions"][0][0]
            .as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        assert!(Engine::default().draft(&c, &v, &[103, 99]).is_none());
    }
    let mut v = s.clone();
    v["myTeam"][0]["championPickIntent"] = json!(99);
    assert!(Engine::default().draft(&c, &v, &[103, 99]).is_none());
    assert!(Engine::default().draft(&c, &s, &[]).is_none());
    assert!(Engine::default().draft(&c, &s, &[103]).is_some());
}
#[test]
fn old_settings_do_not_enable_draft() {
    let c: Config =
        serde_json::from_value(json!({"pick":true,"lock":true,"roles":{"middle":[103]}})).unwrap();
    assert!(!c.auto_pick && !c.pre_pick && !c.auto_ban);
    assert_eq!(c.roles["middle"], vec![103]);
}
#[test]
fn only_confirm_own_hover() {
    let (c, mut s) = fixture();
    let mut engine = Engine::default();
    s["timer"]["phase"] = json!("PLANNING");
    assert!(engine.draft(&c, &s, &[103]).is_some());
    s["timer"]["phase"] = json!("BAN_PICK");
    s["actions"][0][0]["championId"] = json!(99);
    assert!(engine.draft(&c, &s, &[99, 103]).is_none());
    s["actions"][0][0]["championId"] = json!(103);
    assert!(engine.draft(&c, &s, &[103]).is_some());
}

#[test]
fn ban_between_hover_and_pick() {
    let (c, mut s) = fixture();
    let mut engine = Engine::default();
    s["timer"]["phase"] = json!("PLANNING");
    s["actions"][0][0]["isInProgress"] = json!(false);
    assert!(engine.draft(&c, &s, &[103]).is_some());
    s["myTeam"][0]["championPickIntent"] = json!(103);
    s["timer"]["phase"] = json!("BAN_PICK");
    s["actions"].as_array_mut().unwrap().insert(0,json!([
        {"type":"ban","id":2,"actorCellId":3,"isInProgress":true,"completed":false,"championId":0},
        {"type":"ban","id":3,"actorCellId":2,"isInProgress":true,"completed":false,"championId":0}
    ]));
    let (path, data) = engine.draft(&c, &s, &[22, 50]).unwrap();
    assert_eq!(path, "/lol-champ-select/v1/session/actions/3");
    assert_eq!(data, json!({"championId":50,"completed":true}));
    assert!(engine.ban_sent(4, 3));
    assert!(engine.draft(&c, &s, &[50]).is_none());
    s["actions"][0][1]["completed"] = json!(true);
    s["actions"][1][0]["isInProgress"] = json!(true);
    assert_eq!(
        engine.draft(&c, &s, &[103]).unwrap().1,
        json!({"championId":103,"completed":true})
    );
}

#[test]
fn separate_ban_phase_respects_manual_actions_and_turn() {
    let (c, mut s) = fixture();
    s["actions"][0][0]["type"] = json!("ban");
    for phase in ["BAN", "BANNING"] {
        s["timer"]["phase"] = json!(phase);
        let mut engine = Engine::default();
        s["actions"][0][0]["isInProgress"] = json!(false);
        assert!(engine.draft(&c, &s, &[50]).is_none());
        s["actions"][0][0]["isInProgress"] = json!(true);
        s["actions"][0][0]["championId"] = json!(11);
        assert!(engine.draft(&c, &s, &[50]).is_none());
        s["actions"][0][0]["championId"] = json!(0);
        assert!(engine.draft(&c, &s, &[50]).is_some());
    }
}

#[test]
fn empty_ban_lists_use_only_confirmed_grid_candidates() {
    let (c, mut s) = fixture();
    s["actions"][0][0]["type"] = json!("ban");
    let row = json!({"id":50,"disabled":false,"selectionStatus":{"isBanned":false,"pickedByOtherOrBanned":false,"pickIntented":false,"selectedByMe":false,"banIntented":false}});
    let mut backup = row.clone();
    backup["id"] = json!(11);
    for key in [
        "isBanned",
        "pickIntented",
        "banIntented",
        "selectedByMe",
        "pickedByOtherOrBanned",
    ] {
        let mut blocked = row.clone();
        blocked["selectionStatus"][key] = json!(true);
        let ids = nexus::automation::grid_bans(&json!([blocked,backup,{"id":22}]));
        assert_eq!(
            Engine::default().draft(&c, &s, &ids).unwrap().1["championId"],
            11
        );
    }
}

#[test]
fn earlier_pick_after_order_swap_keeps_local_hover() {
    let (c, mut s) = fixture();
    let mut e = Engine::default();
    s["timer"]["phase"] = json!("PLANNING");
    s["myTeam"][0]["summonerId"] = json!(700);
    s["actions"][0][0]["isInProgress"] = json!(false);
    e.draft(&c, &s, &[103]).unwrap();
    s["timer"]["phase"] = json!("BAN_PICK");
    s["myTeam"][0]["championPickIntent"] = json!(103);
    s["actions"] = json!([
        [{"type":"pick","actorCellId":2,"completed":false,"isInProgress":false,"championId":103,"id":9}],
        [{"type":"pick","actorCellId":3,"completed":false,"isInProgress":false,"championId":0,"id":1}]
    ]);
    assert!(e.draft(&c, &s, &[103]).is_none());
    s["actions"][0][0]["isInProgress"] = json!(true);
    let mut manual = s.clone();
    manual["actions"][0][0]["championId"] = json!(99);
    assert!(e.draft(&c, &manual, &[103, 99]).is_none());
    let mut other = s.clone();
    other["myTeam"][0]["summonerId"] = json!(701);
    assert!(e.draft(&c, &other, &[103]).is_none());
    assert_eq!(
        e.draft(&c, &s, &[103]),
        Some((
            "/lol-champ-select/v1/session/actions/9".into(),
            json!({"championId":103,"completed":true})
        ))
    );
    assert!(e.draft(&c, &s, &[103]).is_none());
}
