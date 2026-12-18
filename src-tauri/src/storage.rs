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
        self.0.execute(
            "REPLACE INTO settings VALUES(1,?)",
            [serde_json::to_string(c).map_err(|_| rusqlite::Error::InvalidQuery)?],
        )?;
        Ok(())
    }
    pub fn log(&self, msg: &str) -> Result<()> {
        self.0.execute("INSERT INTO logs(msg) VALUES(?)", [msg])?;
        self.0.execute(
            "DELETE FROM logs WHERE id <= (SELECT max(id)-300 FROM logs)",
            [],
        )?;
        Ok(())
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
        use rusqlite::OptionalExtension;
        self.0
            .query_row("SELECT x,y FROM overlay_position WHERE id=1", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()
    }
    pub fn move_overlay(&self, x: i32, y: i32) -> Result<()> {
        self.0
            .execute("REPLACE INTO overlay_position VALUES(1,?,?)", [x, y])?;
        Ok(())
    }
}
