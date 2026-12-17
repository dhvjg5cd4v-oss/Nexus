use nexus::{
    progress::{Goal, Session},
    storage::Store,
};
use serde_json::json;

#[test]
fn goals_are_private_to_each_queue_and_account() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    let g = Goal {
        start: 2478,
        target: 2500,
        gain: 20,
    };
    db.save_goal("a", 420, Some(g)).unwrap();
    assert_eq!(db.goal("a", 420).unwrap(), Some(g));
    assert_eq!(db.goal("a", 440).unwrap(), None);
    assert_eq!(db.goal("b", 420).unwrap(), None);
    for invalid in [
        Goal { gain: 0, ..g },
        Goal { gain: 101, ..g },
        Goal { target: 12801, ..g },
    ] {
        assert!(db.save_goal("a", 420, Some(invalid)).is_err());
    }
    assert_eq!(db.goal("a", 420).unwrap(), Some(g));
    db.save_goal("a", 420, None).unwrap();
    assert_eq!(db.goal("a", 420).unwrap(), None);
}
#[test]
fn pool_uses_more_than_last_ten_and_ignores_remakes() {
    let me = json!({"puuid":"demo","gameName":"Demo"});
    let ranked = json!({"queues":[{"queueType":"RANKED_SOLO_5x5","tier":"DIAMOND","division":"IV","leaguePoints":78}]});
    let row = json!({"queueId":420,"participants":[{"championId":103,"stats":{"win":true,"kills":2,"deaths":0,"assists":5}}]});
    let mut games = vec![row.clone(); 12];
    games[1]["participants"][0]["stats"]["win"] = json!(false);
    games[2]["endOfGameResult"] = json!("Remake");
    let mut flex = row;
    flex["queueId"] = json!(440);
    games.push(flex);
    let data = Session::default()
        .build(&me, &ranked, Some(&games))
        .unwrap();
    let q = &data.queues[0];
    assert_eq!(q.points, Some(2478));
    assert_eq!(q.games.len(), 10);
    assert_eq!(q.pool.len(), 1);
    assert_eq!(q.pool[0].games, 11);
    assert_eq!(q.pool[0].wins, 10);
    assert_eq!(q.pool[0].totals, Some([22, 0, 55]));
    assert_eq!(data.queues[1].pool[0].games, 1);
    assert!(serde_json::to_value(&data)
        .unwrap()
        .get("account")
        .is_none());
}
#[test]
fn missing_stats_never_become_zero_deaths() {
    let me = json!({"puuid":"demo","gameName":"Demo"});
    let games = [json!({"queueId":420,"participants":[{"championId":99,"stats":{"win":false}}]})];
    let data = Session::default()
        .build(&me, &json!({}), Some(&games))
        .unwrap();
    let q = &data.queues[0];
    assert_eq!(q.points, None);
    assert_eq!(q.pool[0].totals, None);
    assert_eq!(q.pool[0].wins, 0);
}
