use nexus::{
    progress::{build, live},
    storage::Store,
};
use serde_json::json;
#[test]
fn ranked_history_is_personal_sorted_input_and_queue_specific() {
    let me = json!({"puuid":"a","gameName":"Demo","tagLine":"BR1"});
    let game = json!({"queueId":420,"participants":[{"participantId":1,"championId":11,"stats":{"win":false}},{"participantId":2,"championId":103,"stats":{"win":true,"kills":4,"deaths":2,"assists":5}}],"participantIdentities":[{"participantId":2,"player":{"puuid":"a"}}]});
    let mut games = vec![game.clone(); 11];
    let mut loss = game.clone();
    loss["participants"][1]["stats"]["win"] = json!(false);
    games.push(loss.clone());
    loss["queueId"] = json!(440);
    games.insert(1, loss);
    let p = build(&me, &json!({}), Some(&games)).unwrap();
    assert_eq!(p.name, "Demo#BR1");
    assert_eq!(p.queues[0].games.len(), 10);
    assert_eq!(p.queues[0].games[0].kda, Some([4, 2, 5]));
    assert_eq!(p.queues[0].streak, 11);
    assert_eq!(p.queues[1].streak, 0);
    assert_eq!(p.queues[1].games.len(), 1);
    assert!(p.queues[0].lp.is_none());
}
#[test]
fn promotion_and_switching_accounts() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    let me = json!({"puuid":"a","gameName":"Demo"});
    let mut r = json!({"queueMap":{"RANKED_SOLO_5x5":{"tier":"GOLD","division":"II","leaguePoints":94,"wins":13,"losses":8}}});
    let mut first = build(&me, &r, None).unwrap();
    db.daily("a", 420, &mut first.queues[0], 1700000000)
        .unwrap();
    r["queueMap"]["RANKED_SOLO_5x5"] =
        json!({"tier":"GOLD","division":"I","leaguePoints":16,"wins":14,"losses":8});
    let mut p = build(&me, &r, None).unwrap();
    db.daily("a", 420, &mut p.queues[0], 1700000010).unwrap();
    assert_eq!(p.queues[0].delta, Some(22));
    assert!(!p.queues[0].history_ok);
    let mut other = build(&json!({"puuid":"b","gameName":"Demo"}), &r, None).unwrap();
    db.daily("b", 420, &mut other.queues[0], 1700000010)
        .unwrap();
    assert_eq!(other.queues[0].delta, Some(0));
}
#[test]
fn live_uses_only_unique_active_player() {
    let mut data = json!({"gameData":{"gameTime":91.5},"activePlayer":{"riotId":"Me#1","currentGold":212.5},"allPlayers":[{"riotId":"Other#1"},{"riotId":"Me#1","championName":"Ahri","scores":{"creepScore":7,"wardScore":1.2,"kills":1,"deaths":0,"assists":2}}]});
    let v = live(&data).unwrap();
    assert_eq!(v.kda, Some([1, 0, 2]));
    assert_eq!(v.gold, Some(212));
    assert_eq!(v.cs, Some(7));
    data["allPlayers"][0]["riotId"] = json!("Me#1");
    assert!(live(&data).is_none());
}
#[test]
fn lp_storage_is_bounded_and_separate() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    for i in 0..20 {
        db.changes("a", 420, i).unwrap();
    }
    assert_eq!(db.changes("a", 420, 19).unwrap(), vec![1; 10]);
    assert!(db.changes("b", 420, 10).unwrap().is_empty());
    assert!(db.changes("a", 440, 10).unwrap().is_empty());
}
