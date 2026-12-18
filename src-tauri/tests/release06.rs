use nexus::{progress::Session, storage::Store};
use serde_json::{json, Value};

fn entry(i: u64) -> Value {
    json!({"gameCreation":1700000000000u64-i*3600000,"gameDuration":1800,"queueId":420,
        "participants":[{"championId":103,"stats":{"kills":10,"deaths":0,"assists":5,
        "win":i!=2,"totalMinionsKilled":180,"neutralMinionsKilled":30,
        "goldEarned":10000+i,"totalDamageDealtToChampions":20000,"visionScore":12}}]})
}
fn report(games: &[Value]) -> nexus::progress::Progress {
    Session::default()
        .build(
            &json!({"puuid":"x","gameName":"Test"}),
            &json!({}),
            Some(games),
        )
        .unwrap()
}
#[test]
fn comparisons_use_only_the_previous_ten_in_the_same_queue() {
    let mut games = (0..15).map(entry).collect::<Vec<_>>();
    let mut flex = entry(0);
    flex["queueId"] = json!(440);
    games.insert(1, flex);
    let mut remake = entry(0);
    remake["endOfGameResult"] = json!("Remake");
    games.insert(2, remake);
    let p = report(&games);
    let g = &p.queues[0].games[0];
    assert_eq!(g.date, Some(1700000000000));
    assert_eq!(g.comparison["farm"].value, Some(210.));
    assert_eq!(g.comparison["cs_min"].value, Some(7.));
    assert_eq!(g.comparison["kda"].value, Some(15.));
    assert_eq!(g.comparison["gold"].count, 10);
    assert_eq!(g.comparison["gold"].average, Some(10005.5));
    assert_eq!(p.queues[0].games[9].comparison["gold"].count, 5);
    assert_eq!(p.queues[1].games[0].comparison["gold"].average, None);
    assert_eq!(p.queues[0].records["streak"].value, 12.);
    assert_eq!(p.queues[0].records["gold"].value, 10014.);
}
#[test]
fn incomplete_matches_do_not_create_fake_values() {
    let mut games = vec![entry(0), entry(1), entry(2)];
    games[0]["gameCreation"] = Value::Null;
    games[0]["gameDuration"] = json!(0);
    games[1]["participants"][0]["stats"]["visionScore"] = Value::Null;
    let p = report(&games);
    let g = &p.queues[0].games[0];
    assert_eq!(g.date, None);
    assert_eq!(g.comparison["cs_min"].value, None);
    assert_eq!(g.comparison["vision"].count, 1);
    assert_eq!(g.comparison["vision"].average, Some(12.));
    assert_eq!(g.comparison["damage"].count, 2);
}
#[test]
fn personal_bests_survive_new_windows_and_stay_separate() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    let first = report(&[entry(0), entry(1)]);
    let records = &first.queues[0].records;
    db.personal_bests("a", 420, records).unwrap();
    let smaller = report(&[entry(0)]);
    let next = db
        .personal_bests("a", 420, &smaller.queues[0].records)
        .unwrap();
    assert_eq!(next["streak"].value, 2.);
    assert_eq!(next["gold"].value, 10001.);
    assert_eq!(next["gold"].date, Some(1699996400000));
    assert!(db
        .personal_bests("a", 440, &Default::default())
        .unwrap()
        .is_empty());
    assert!(db
        .personal_bests("b", 420, &Default::default())
        .unwrap()
        .is_empty());
    assert_eq!(
        db.personal_bests("a", 420, &Default::default()).unwrap(),
        next
    );
}
