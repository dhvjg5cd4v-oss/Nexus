pub mod advisor;
pub mod automation;
pub mod lcu;
pub mod loadout;
pub mod notifications;
pub mod overlay;
pub mod performance;
pub mod progress;
pub mod report;
pub mod storage;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub profile_id: i64,
    pub notifications: notifications::Options,
    pub overlay: overlay::Options,
    pub accept: bool,
    pub delay: u64,
    pub auto_runes: bool,
    pub auto_spells: bool,
    pub pick_delay: u64,
    pub ban_delay: u64,
    pub profiles: BTreeMap<String, loadout::Profile>,
    pub auto_pick: bool,
    pub pre_pick: bool,
    pub auto_ban: bool,
    pub bans: BTreeMap<String, Vec<u32>>,
    pub roles: BTreeMap<String, Vec<u32>>,
    pub reviewed: String,
    pub folder: String,
}
#[derive(Clone, Default, Serialize)]
pub struct Status {
    #[serde(skip)]
    pub pick_turn: bool,
    pub installed: bool,
    pub detected: bool,
    pub online: bool,
    pub phase: String,
    pub version: String,
    pub champion: u32,
    pub draft: Option<advisor::Draft>,
    pub role: String,
    #[serde(skip)]
    pub game: Option<u64>,
    pub simulation: bool,
    pub diagnostic: String,
}
