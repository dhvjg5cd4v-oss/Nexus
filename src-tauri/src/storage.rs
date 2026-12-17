use crate::Config;
use rusqlite::{Connection, Result};
pub struct Store(Connection);
impl Store {
    pub fn open(path: &std::path::Path) -> Result<Self> {
        let db = Connection::open(path)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS settings(id INTEGER PRIMARY KEY,data TEXT);CREATE TABLE IF NOT EXISTS logs(id INTEGER PRIMARY KEY, ts TEXT DEFAULT (time('now','localtime')), msg TEXT);")?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS ladder(id INTEGER PRIMARY KEY, account TEXT, queue INTEGER, points INTEGER);")?;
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
        self.0.execute("INSERT INTO ladder(account,queue,points) SELECT ?1,?2,?3 WHERE ?3 IS NOT (SELECT points FROM ladder WHERE account=?1 AND queue=?2 ORDER BY id DESC LIMIT 1)",args)?;
        self.0.execute("DELETE FROM ladder WHERE account=?1 AND queue=?2 AND id NOT IN (SELECT id FROM ladder WHERE account=?1 AND queue=?2 ORDER BY id DESC LIMIT 11)",rusqlite::params![account,qid])?;
        let mut stmt = self
            .0
            .prepare("SELECT points FROM ladder WHERE account=?1 AND queue=?2 ORDER BY id DESC")?;
        let values = stmt
            .query_map(rusqlite::params![account, qid], |r| r.get::<_, i64>(0))?
            .collect::<Result<Vec<_>>>()?;
        Ok(values.windows(2).map(|w| w[0] - w[1]).collect())
    }
}
