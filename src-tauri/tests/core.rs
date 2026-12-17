use nexus::{automation::Engine, skins, storage::Store, Config};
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
fn draft() {
    let mut e = Engine::default();
    let mut c = Config::default();
    let mut s = json!({"gameId":4,"localPlayerCellId":2,"myTeam":[{"cellId":2,"assignedPosition":"middle","championId":0}],"actions":[[{"type":"pick","actorCellId":2,"completed":false,"isInProgress":true,"championId":0,"id":1}]]});
    c.roles.insert("middle".into(), vec![99, 103]);
    assert!(e.draft(&c, &s, &[103]).is_none());
    c.pick = true;
    assert_eq!(e.draft(&c, &s, &[103]).unwrap().1["championId"], 103);
    assert!(e.draft(&c, &s, &[103]).is_none());
    s["actions"][0][0]["championId"] = json!(99);
    assert!(e.draft(&c, &s, &[99]).is_none());
    c.lock = true;
    assert_eq!(
        e.draft(&c, &s, &[99]).unwrap().1,
        json!({"championId":99,"completed":true})
    );
    s["actions"][0][0]["completed"] = json!(true);
    assert!(Engine::default().draft(&c, &s, &[99]).is_none());
}
#[test]
fn ownership() {
    let list = json!([{"id":103001,"championId":103,"ownership":{"owned":true},"chromas":[{"id":103002,"ownership":{"owned":false}}]}]);
    assert!(skins::selection(&list, 103, 103001).is_some());
    assert!(skins::selection(&list, 103, 103002).is_none());
    assert!(skins::selection(&list, 99, 103001).is_none());
}
#[test]
fn persistence() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    let mut c = db.load().unwrap();
    c.preferred.insert(103, 103001);
    db.save(&c).unwrap();
    assert!(db.load().unwrap() == c);
    db.log("online").unwrap();
    assert_eq!(db.recent().unwrap()[0].1, "online");
}
#[test]
fn wrong_turn_and_missing_data() {
    let mut e = Engine::default();
    let c = Config {
        lock: true,
        ..Default::default()
    };
    let mut s = json!({"gameId":1,"localPlayerCellId":3,"myTeam":[{"cellId":3}],"actions":[[{"type":"pick","actorCellId":3,"completed":false,"isInProgress":false,"championId":22,"id":5}]]});
    assert!(e.draft(&c, &s, &[22]).is_none());
    s["actions"][0][0]["isInProgress"] = json!(true);
    assert!(e.draft(&c, &s, &[]).is_none());
    assert!(e.draft(&c, &json!({}), &[22]).is_none());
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
        paused: false,
        db: Store::open(":memory:".as_ref()).unwrap(),
        config: Config::default(),
        status: Default::default(),
        apply: None,
    }))));
}
