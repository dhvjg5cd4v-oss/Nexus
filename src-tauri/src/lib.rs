pub mod automation;
pub mod lcu;
pub mod skins;
pub mod storage;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub accept: bool,
    pub delay: u64,
    pub pick: bool,
    pub lock: bool,
    pub auto_skin: bool,
    pub roles: BTreeMap<String, Vec<u32>>,
    pub favorites: Vec<u32>,
    pub preferred: BTreeMap<u32, u32>,
    pub reviewed: String,
    pub folder: String,
}
#[derive(Clone, Default, Serialize)]
pub struct Status {
    pub installed: bool,
    pub detected: bool,
    pub online: bool,
    pub phase: String,
    pub version: String,
    pub champion: u32,
    pub role: String,
    pub skin: u32,
    pub skin_note: String,
    #[serde(skip)]
    pub game: Option<u64>,
    pub simulation: bool,
    pub diagnostic: String,
}
