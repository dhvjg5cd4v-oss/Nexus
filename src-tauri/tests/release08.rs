use nexus::{
    notifications::Options,
    progress::{build, Queue},
    storage::Store,
    Config, Status,
};
use serde_json::{json, Value};

fn midnight() -> i64 {
    rusqlite::Connection::open_in_memory()
        .unwrap()
        .query_row("SELECT unixepoch('2026-12-18 00:00:00','utc')", [], |r| {
            r.get(0)
        })
        .unwrap()
}
fn game(id: i64, ended: i64, win: bool) -> Value {
    json!({"gameId":id,"queueId":420,"gameCreation":(ended-1800)*1000,"gameDuration":1800,"participants":[{"championId":103,"stats":{"win":win}}]})
}
fn sample(rows: Option<&[Value]>, points: Option<i64>) -> Queue {
    let mut p = build(&json!({"puuid":"a","gameName":"Demo"}), &json!({}), rows).unwrap();
    let mut q = p.queues.remove(0);
    q.points = points;
    q
}
#[test]
fn twenty_games_survive_restart_partial_history_and_midnight() {
    let path = std::env::temp_dir().join(format!(
        "nexus-daily-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let end = midnight();
    let mut games: Vec<_> = (1..=20)
        .rev()
        .map(|i| game(i, end - 63000 + i * 3000, i > 3))
        .collect();
    let mut remake = game(21, end - 1234, true);
    remake["endOfGameResult"] = json!("Remake");
    games.push(remake);
    games.push(game(1, end - 60000, false));
    games.push(game(22, end - 87000, false));
    {
        let db = Store::open(&path).unwrap();
        db.daily("a", 420, &mut sample(Some(&[]), Some(1700)), end - 72000)
            .unwrap();
        let mut q = sample(Some(&games), Some(1942));
        assert_eq!(q.games.len(), 10);
        db.daily("a", 420, &mut q, end - 1000).unwrap();
        assert_eq!(
            (q.wins, q.losses, q.delta, q.partial_lp),
            (Some(17), Some(3), Some(242), false)
        );
    }
    let db = Store::open(&path).unwrap();
    for subset in [None, Some(&games[..2]), Some(&games[..])] {
        let mut q = sample(subset, None);
        db.daily("a", 420, &mut q, end - 60).unwrap();
        assert_eq!((q.wins, q.losses, q.delta), (Some(17), Some(3), Some(242)));
    }
    for (account, queue) in [("a", 440), ("b", 420)] {
        let mut q = sample(Some(&[]), Some(1234));
        db.daily(account, queue, &mut q, end - 1).unwrap();
        assert_eq!((q.wins, q.losses, q.delta), (Some(0), Some(0), Some(0)));
    }
    let mut next = sample(Some(&games), Some(1942));
    db.daily("a", 420, &mut next, end).unwrap();
    assert_eq!(
        (next.wins, next.losses, next.delta),
        (Some(0), Some(0), Some(0))
    );
    assert_eq!(next.days[1].date, "2026-12-17");
    assert_eq!(next.days[1].delta, Some(242));
    let mut after = sample(Some(&[game(23, end + 30, false)]), Some(1922));
    db.daily("a", 420, &mut after, end + 60).unwrap();
    assert_eq!(
        (after.wins, after.losses, after.delta),
        (Some(0), Some(1), Some(-20))
    );
    drop(db);
    std::fs::remove_file(path).unwrap();
}
#[test]
fn missing_opening_is_marked_and_previous_close_can_restore_it() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    let t = midnight();
    db.daily("a", 420, &mut sample(Some(&[]), Some(1600)), t - 100)
        .unwrap();
    for (account, delta, partial) in [("a", 20, false), ("b", 0, true)] {
        let mut q = sample(Some(&[game(1, t + 2000, true)]), Some(1620));
        db.daily(account, 420, &mut q, t + 3000).unwrap();
        assert_eq!(
            (q.wins, q.delta, q.partial_lp),
            (Some(1), Some(delta), partial)
        );
    }
}
#[test]
fn profiles_migrate_once_and_restore_automation_without_changing_privacy() {
    let db = Store::open(":memory:".as_ref()).unwrap();
    let mut legacy: Config = serde_json::from_value(
        json!({"auto_pick":true,"roles":{"top":[103]},"reviewed":"v1","pick_delay":900}),
    )
    .unwrap();
    legacy.folder = "path".into();
    let mut a = db.activate("first", &legacy).unwrap();
    assert!(a.auto_pick);
    a.bans.insert("top".into(), vec![10]);
    db.save(&a).unwrap();
    let mut b = db.activate("second", &db.load().unwrap()).unwrap();
    assert_ne!(a.profile_id, b.profile_id);
    assert!(b.roles.is_empty() && b.bans.is_empty() && !b.auto_pick && b.reviewed.is_empty());
    assert_eq!(b.folder, "path");
    b.overlay.streamer = true;
    b.notifications.ready = true;
    b.auto_ban = true;
    db.save(&b).unwrap();
    let restored = db.activate("first", &db.load().unwrap()).unwrap();
    assert!(
        restored.notifications.ready
            && restored.overlay.streamer
            && restored.auto_pick
            && !restored.auto_ban
    );
    assert_eq!(restored.pick_delay, 900);
    assert_eq!(restored.bans["top"], vec![10]);
    assert_eq!(restored.roles["top"], vec![103]);
    assert!(db.activate("second", &restored).unwrap().auto_ban);
    assert!(db.activate("", &restored).is_err());
}
#[test]
fn notices_are_opt_in_and_only_on_transitions() {
    let all = Options {
        ready: true,
        select: true,
        end: true,
        pick: true,
    };
    let mut old = Status::default();
    for (phase, pick) in [
        ("ReadyCheck", false),
        ("ChampSelect", false),
        ("ChampSelect", true),
        ("EndOfGame", false),
    ] {
        let new = Status {
            phase: phase.into(),
            online: true,
            pick_turn: pick,
            ..Default::default()
        };
        assert!(Options::default().notice(&old, &new).is_none());
        assert!(all.notice(&old, &new).is_some());
        assert!(all.notice(&new, &new).is_none());
        old = new;
    }
    assert!(all.notice(&old, &Status::default()).is_none());
}
