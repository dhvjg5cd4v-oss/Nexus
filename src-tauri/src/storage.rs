use crate::Config;
use rusqlite::{Connection, Result};
pub struct Store(Connection);
impl Store {
    pub fn open(path: &std::path::Path) -> Result<Self> {
        let db = Connection::open(path)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS settings(id INTEGER PRIMARY KEY,data TEXT);CREATE TABLE IF NOT EXISTS logs(id INTEGER PRIMARY KEY, ts TEXT DEFAULT (time('now','localtime')), msg TEXT);")?;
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
