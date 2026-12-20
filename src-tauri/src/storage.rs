use crate::{progress::Goal, Config};
use rusqlite::{Connection, Result};
pub struct Store(Connection);
impl Store {
    pub fn open(path: &std::path::Path) -> Result<Self> {
        let db = Connection::open(path)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS settings(id INTEGER PRIMARY KEY,data TEXT);CREATE TABLE IF NOT EXISTS logs(id INTEGER PRIMARY KEY, ts TEXT DEFAULT (time('now','localtime')), msg TEXT);")?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS ladder(id INTEGER PRIMARY KEY, account TEXT, queue INTEGER, points INTEGER);")?;
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('ladder') WHERE name='observed')",
            [],
            |row| row.get::<_, bool>(0),
        )? {
            db.execute_batch("ALTER TABLE ladder ADD COLUMN observed INTEGER")?;
        }
        db.execute_batch("CREATE INDEX IF NOT EXISTS ladder_account ON ladder(account,queue,id)")?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS goals(account TEXT NOT NULL, queue INTEGER NOT NULL, target INTEGER NOT NULL, gain INTEGER NOT NULL, start INTEGER NOT NULL, PRIMARY KEY(account,queue))")?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS personal_bests(account TEXT NOT NULL, queue INTEGER NOT NULL, data TEXT NOT NULL, PRIMARY KEY(account,queue))")?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS overlay_position(id INTEGER PRIMARY KEY,x INTEGER,y INTEGER)")?;
        db.execute_batch(include_str!("daily.sql"))?;
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('daily_games') WHERE name='duration')",
            [],
            |r| r.get::<_, bool>(0),
        )? {
            db.execute_batch("ALTER TABLE daily_games ADD COLUMN duration INTEGER")?;
        }
        Ok(Self(db))
    }
    pub fn load(&self) -> Result<Config> {
        use rusqlite::OptionalExtension;
        let raw: Option<String> = self
            .0
            .query_row("SELECT data FROM settings WHERE id=1", [], |r| r.get(0))
            .optional()?;
        raw.map(|s| serde_json::from_str(&s).map_err(|_| rusqlite::Error::InvalidQuery))
            .unwrap_or(Ok(Config::default()))
    }
    pub fn save(&self, c: &Config) -> Result<()> {
        let tx = self.0.unchecked_transaction()?;
        Self::save_config(&tx, c)?;
        tx.commit()
    }
    fn save_config(tx: &rusqlite::Transaction, c: &Config) -> Result<()> {
        let data = serde_json::to_string(c).map_err(|_| rusqlite::Error::InvalidQuery)?;
        if c.profile_id != 0
            && tx.execute(
                "UPDATE account_profiles SET data=? WHERE id=?",
                rusqlite::params![data, c.profile_id],
            )? != 1
        {
            return Err(rusqlite::Error::InvalidQuery);
        }
        tx.execute("REPLACE INTO settings VALUES(1,?)", [data])?;
        Ok(())
    }
    pub fn activate(&self, account: &str, current: &Config) -> Result<Config> {
        use rusqlite::OptionalExtension;
        if account.is_empty() {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let tx = self.0.unchecked_transaction()?;
        let existing = tx
            .query_row(
                "SELECT id,data FROM account_profiles WHERE account=?",
                [account],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
            )
            .optional()?;
        let mut c = if let Some((id, raw)) = existing {
            let mut saved: Config =
                serde_json::from_str(&raw).map_err(|_| rusqlite::Error::InvalidQuery)?;
            saved.profile_id = id;
            saved
        } else {
            // Only the first account inherits pre-0.8 settings.
            let mut created = if current.profile_id == 0 {
                current.clone()
            } else {
                Config::default()
            };
            tx.execute(
                "INSERT INTO account_profiles(account,data) VALUES(?,'{}')",
                [account],
            )?;
            created.profile_id = tx.last_insert_rowid();
            created
        };
        c.overlay = current.overlay.clone();
        c.folder = current.folder.clone();
        c.notifications = current.notifications.clone();
        Self::save_config(&tx, &c)?;
        tx.commit()?;
        Ok(c)
    }
    pub fn log(&self, msg: &str) -> Result<()> {
        self.0.execute("INSERT INTO logs(msg) VALUES(?)", [msg])?;
        self.0.execute(
            "DELETE FROM logs WHERE id <= (SELECT max(id)-300 FROM logs)",
            [],
        )?;
        Ok(())
    }
    pub fn latest_log(&self) -> Result<i64> {
        self.0
            .query_row("SELECT COALESCE(MAX(id),0) FROM logs", [], |r| r.get(0))
    }
    pub fn recent(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .0
            .prepare("SELECT ts,msg FROM logs ORDER BY id DESC LIMIT 100")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }
}
impl Store {
    pub fn changes(&self, account: &str, qid: u64, points: i64) -> Result<Vec<i64>> {
        let args = rusqlite::params![account, qid, points];
        self.0.execute("INSERT INTO ladder(account,queue,points,observed) SELECT ?1,?2,?3,unixepoch() WHERE ?3 IS NOT (SELECT points FROM ladder WHERE account=?1 AND queue=?2 ORDER BY id DESC LIMIT 1) OR NOT EXISTS(SELECT 1 FROM ladder WHERE account=?1 AND queue=?2 AND observed>=unixepoch()-86400)",args)?;
        self.0.execute("DELETE FROM ladder WHERE account=?1 AND queue=?2 AND (observed IS NULL OR observed < unixepoch()-2678400) AND id NOT IN (SELECT id FROM ladder WHERE account=?1 AND queue=?2 ORDER BY id DESC LIMIT 11)",rusqlite::params![account,qid])?;
        let mut stmt = self
            .0
            .prepare("SELECT points FROM ladder WHERE account=?1 AND queue=?2 ORDER BY id DESC")?;
        let values = stmt
            .query_map(rusqlite::params![account, qid], |r| r.get::<_, i64>(0))?
            .collect::<Result<Vec<_>>>()?;
        Ok(values
            .windows(2)
            .map(|w| w[0] - w[1])
            .filter(|d| *d != 0)
            .take(10)
            .collect())
    }
    pub fn series(&self, account: &str, qid: u64) -> Result<Vec<(i64, i64)>> {
        let mut stmt=self.0.prepare("SELECT observed,points FROM ladder WHERE account=?1 AND queue=?2 AND observed>=unixepoch()-2678400 ORDER BY id")?;
        let rows = stmt.query_map(rusqlite::params![account, qid], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
        rows.collect()
    }
}

impl Store {
    pub fn goal(&self, account: &str, queue: u64) -> Result<Option<Goal>> {
        use rusqlite::OptionalExtension;
        self.0
            .query_row(
                "SELECT target,gain,start FROM goals WHERE account=? AND queue=?",
                rusqlite::params![account, queue],
                |r| {
                    Ok(Goal {
                        target: r.get(0)?,
                        gain: r.get(1)?,
                        start: r.get(2)?,
                    })
                },
            )
            .optional()
    }
    pub fn save_goal(&self, account: &str, queue: u64, goal: Option<Goal>) -> Result<()> {
        if let Some(g) = goal {
            if !(0..=12800).contains(&g.target) || !(1..=100).contains(&g.gain) {
                return Err(rusqlite::Error::InvalidQuery);
            }
            self.0.execute(
                "REPLACE INTO goals(account,queue,target,gain,start) VALUES(?,?,?,?,?)",
                rusqlite::params![account, queue, g.target, g.gain, g.start],
            )?;
        } else {
            self.0.execute(
                "DELETE FROM goals WHERE account=? AND queue=?",
                rusqlite::params![account, queue],
            )?;
        }
        Ok(())
    }
}

impl Store {
    pub fn personal_bests(
        &self,
        account: &str,
        queue: u64,
        observed: &crate::report::Records,
    ) -> Result<crate::report::Records> {
        use rusqlite::OptionalExtension;
        let raw: Option<String> = self
            .0
            .query_row(
                "SELECT data FROM personal_bests WHERE account=? AND queue=?",
                rusqlite::params![account, queue],
                |r| r.get(0),
            )
            .optional()?;
        let mut saved: crate::report::Records =
            serde_json::from_str(raw.as_deref().unwrap_or("{}"))
                .map_err(|_| rusqlite::Error::InvalidQuery)?;
        for (key, best) in observed {
            crate::report::improve(&mut saved, key, *best);
        }
        let encoded = serde_json::to_string(&saved).map_err(|_| rusqlite::Error::InvalidQuery)?;
        if !saved.is_empty() && raw.as_deref() != Some(encoded.as_str()) {
            self.0.execute(
                "REPLACE INTO personal_bests(account,queue,data) VALUES(?,?,?)",
                rusqlite::params![account, queue, encoded],
            )?;
        }
        Ok(saved)
    }
}

impl Store {
    pub fn overlay_position(&self) -> Result<Option<(i32, i32)>> {
        self.widget_position(1)
    }
    pub fn widget_position(&self, id: usize) -> Result<Option<(i32, i32)>> {
        use rusqlite::OptionalExtension;
        self.0
            .query_row("SELECT x,y FROM overlay_position WHERE id=?", [id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()
    }
    pub fn move_overlay(&self, x: i32, y: i32) -> Result<()> {
        self.move_widget(1, x, y)
    }
    pub fn restore_widgets(&self, positions: &[Option<(i32, i32)>]) -> Result<()> {
        let tx = self.0.unchecked_transaction()?;
        tx.execute("DELETE FROM overlay_position", [])?;
        for (index, position) in positions.iter().enumerate() {
            if let Some((x, y)) = position {
                self.move_widget(index + 1, *x, *y)?;
            }
        }
        tx.commit()
    }
    pub fn move_widget(&self, id: usize, x: i32, y: i32) -> Result<()> {
        self.0.execute(
            "REPLACE INTO overlay_position VALUES(?,?,?)",
            rusqlite::params![id, x, y],
        )?;
        Ok(())
    }
}

impl Store {
    pub fn local_day(&self) -> Result<String> {
        self.0
            .query_row("SELECT date('now','localtime')", [], |r| r.get(0))
    }

    pub fn daily(
        &self,
        account: &str,
        queue: u64,
        q: &mut crate::progress::Queue,
        now: i64,
    ) -> Result<()> {
        use crate::progress::Day;
        use rusqlite::{params, OptionalExtension};
        let tx = self.0.unchecked_transaction()?;
        let today: String =
            tx.query_row("SELECT date(?1,'unixepoch','localtime')", [now], |r| {
                r.get(0)
            })?;
        let key = params![account, queue, today];
        {
            let mut insert = tx.prepare(
                "INSERT INTO daily_games(account,queue,game,ended,day,win,duration)
                SELECT ?1,?2,?3,?4,date(?4,'unixepoch','localtime'),?5,?7
                WHERE date(?4,'unixepoch','localtime') BETWEEN date(?6,'start of month','-11 months','-6 days') AND ?6
                ON CONFLICT(account,queue,game) DO UPDATE SET duration=excluded.duration,ended=excluded.ended,day=excluded.day
                WHERE daily_games.duration IS NULL AND excluded.duration IS NOT NULL",
            )?;
            for g in &q.results {
                insert.execute(params![
                    account, queue, g.id, g.ended, g.win, today, g.duration
                ])?;
            }
        }
        tx.execute(
            "DELETE FROM daily_games WHERE account=?1 AND queue=?2 AND day<date(?3,'start of month','-11 months','-6 days')",
            key,
        )?;
        tx.execute(
            "DELETE FROM daily_rank WHERE account=?1 AND queue=?2 AND day<date(?3,'start of month','-11 months','-6 days')",
            key,
        )?;
        if let Some(points) = q.points {
            // Never move the opening balance on reconnect. Prefer the last
            // previous reading unless older games ended after that reading.
            let changed = tx.execute(
                "UPDATE daily_rank SET closing=?4,observed=?5
              WHERE account=?1 AND queue=?2 AND day=?3",
                params![account, queue, today, points, now],
            )?;
            if changed == 0 {
                let prior=tx.query_row("SELECT value,stamp FROM (
                    SELECT closing AS value,observed AS stamp FROM daily_rank
                    WHERE account=?1 AND queue=?2 AND day< ?3
                    UNION ALL SELECT points,observed FROM ladder
                    WHERE account=?1 AND queue=?2 AND date(observed,'unixepoch','localtime')< ?3
                ) WHERE stamp>=unixepoch(?3,'-1 day','utc')
                AND NOT EXISTS(SELECT 1 FROM daily_games WHERE account=?1 AND queue=?2 AND day< ?3 AND ended>stamp)
                ORDER BY stamp DESC LIMIT 1",key,|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?))).optional()?;
                let first = tx
                    .query_row(
                        "SELECT points,observed FROM ladder WHERE account=?1 AND queue=?2
                    AND date(observed,'unixepoch','localtime')=?3 ORDER BY id LIMIT 1",
                        key,
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?;
                let (base, started) = prior.or(first).unwrap_or((points, now));
                tx.execute(
                    "INSERT INTO daily_rank VALUES(?,?,?,?,?,?,?)",
                    params![account, queue, today, base, started, points, now],
                )?;
            }
        }
        // Store rank labels independently of LP, including changes within a day.
        if let Some(grade) =
            crate::progress::grade(&q.tier, &q.division).filter(|_| q.points.is_some())
        {
            tx.execute(
                "INSERT INTO rank_steps(account,queue,observed,grade)
              SELECT ?1,?2,?3,?4 WHERE ?4 IS NOT (SELECT grade FROM rank_steps
              WHERE account=?1 AND queue=?2 ORDER BY id DESC LIMIT 1)",
                params![account, queue, now, grade],
            )?;
        }
        // Retain the preceding observation as a baseline for the oldest month.
        tx.execute(
            "DELETE FROM rank_steps WHERE account=?1 AND queue=?2 AND id<(
          SELECT max(id) FROM rank_steps WHERE account=?1 AND queue=?2
          AND observed<unixepoch(?3,'start of month','-11 months','utc'))",
            key,
        )?;
        let steps = {
            let mut query = tx.prepare(
                "WITH transitions AS (
            SELECT id,datetime(observed,'unixepoch','localtime') AS stamp,grade,
            lag(grade) OVER (ORDER BY id) AS previous FROM rank_steps WHERE account=?1 AND queue=?2)
            SELECT stamp,previous,grade FROM transitions WHERE previous IS NOT NULL
            AND stamp>=date(?3,'start of month','-11 months') ORDER BY id DESC",
            )?;
            let rows = query.query_map(key, |r| {
                Ok(crate::progress::RankStep {
                    stamp: r.get(0)?,
                    before: r.get(1)?,
                    after: r.get(2)?,
                })
            })?;
            rows.collect::<Result<Vec<_>>>()?
        };
        let days = {
            let mut stmt = tx.prepare(
                "WITH totals AS (
                SELECT day,sum(win) AS wins,sum(1-win) AS losses,min(ended) AS first_game,max(ended) AS last_game,sum(duration) AS seconds,count(duration) AS timed
                FROM daily_games WHERE account=?1 AND queue=?2 GROUP BY day
            ), dates AS (
                SELECT ?3 AS day UNION SELECT day FROM totals UNION
                SELECT day FROM daily_rank WHERE account=?1 AND queue=?2 AND closing<>opening
            )
            SELECT d.day,coalesce(wins,0),coalesce(losses,0),closing-opening,
                coalesce(first_game<=started OR last_game>observed,0),seconds,coalesce(timed,0)
            FROM dates d LEFT JOIN totals t ON t.day=d.day
            LEFT JOIN daily_rank r ON r.day=d.day AND r.account=?1 AND r.queue=?2
            WHERE d.day<=?3 ORDER BY d.day DESC",
            )?;
            let rows = stmt.query_map(key, |r| {
                Ok(Day {
                    date: r.get(0)?,
                    wins: r.get(1)?,
                    losses: r.get(2)?,
                    delta: r.get(3)?,
                    partial_lp: r.get(4)?,
                    seconds: r.get(5)?,
                    timed: r.get(6)?,
                })
            })?;
            rows.collect::<Result<Vec<_>>>()?
        };
        tx.commit()?;
        if let Some(d) = days.first() {
            if q.history_ok || d.wins + d.losses > 0 {
                q.wins = Some(d.wins);
                q.losses = Some(d.losses);
            }
            q.delta = d.delta;
            q.partial_lp = d.partial_lp;
        }
        q.steps = steps;
        q.days = days;
        Ok(())
    }
}
