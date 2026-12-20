use nexus::{
    progress::{build, Queue},
    storage::Store,
};
use serde_json::{json, Value};
fn queue(rows: &[Value], tier: &str, division: &str, lp: i64) -> Queue {
    build(&json!({"puuid":"a","gameName":"Demo"}),&json!({"queueMap":{"RANKED_SOLO_5x5":{"tier":tier,"division":division,"leaguePoints":lp}}}),Some(rows)).unwrap().queues.remove(0)
}
#[test]
fn migration_backfills_duration_once_and_survives_months() {
    let path = std::env::temp_dir().join(format!(
        "nexus14-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let now = 1797600000i64;
    let ended = now - 50 * 86400;
    {
        let db = rusqlite::Connection::open(&path).unwrap();
        db.execute_batch(include_str!("../src/daily.sql")).unwrap();
        db.execute(
            "INSERT INTO daily_games VALUES ('a',420,1,?1,date(?1,'unixepoch','localtime'),1)",
            [ended],
        )
        .unwrap();
    }
    let game = json!({"queueId":420,"gameId":1,"gameCreation":(ended-1800)*1000,"gameDuration":1800,"participants":[{"championId":103,"stats":{"win":true}}]});
    for rows in [vec![], vec![game.clone(), game], vec![]]
        .into_iter()
        .enumerate()
    {
        let store = Store::open(&path).unwrap();
        let mut q = queue(&rows.1, "GOLD", "III", 20);
        store.daily("a", 420, &mut q, now).unwrap();
        assert_eq!(q.days.len(), 2);
        assert_eq!(q.days[1].wins, 1);
        assert_eq!(q.days[1].seconds, (rows.0 > 0).then_some(1800));
        assert_eq!(q.days[1].timed, u64::from(rows.0 > 0));
    }
    std::fs::remove_file(path).unwrap()
}
#[test]
fn transitions_ignore_lp_changes_and_separate_accounts_and_queues() {
    let store = Store::open(":memory:".as_ref()).unwrap();
    let mut now = 1797600000;
    let mut read = |account, qid, tier, div, lp| {
        now += 30;
        let mut q = queue(&[], tier, div, lp);
        store.daily(account, qid, &mut q, now).unwrap();
        q.steps
            .into_iter()
            .map(|s| (s.before, s.after))
            .collect::<Vec<_>>()
    };
    assert!(read("a", 420, "DIAMOND", "I", 98).is_empty());
    assert!(read("a", 420, "DIAMOND", "I", 99).is_empty());
    assert_eq!(read("a", 420, "MASTER", "I", 10), [(27, 28)]);
    assert!(read("b", 420, "GOLD", "I", 85).is_empty());
    assert!(read("a", 440, "GOLD", "I", 85).is_empty());
    assert_eq!(
        read("a", 420, "GRANDMASTER", "I", 400),
        [(28, 29), (27, 28)]
    );
    assert_eq!(
        read("a", 420, "MASTER", "I", 390),
        [(29, 28), (28, 29), (27, 28)]
    );
}
