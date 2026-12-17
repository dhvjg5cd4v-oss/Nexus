use crate::{automation::local, Config};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

pub const PAGES: &str = "/lol-perks/v1/pages";
pub const CURRENT: &str = "/lol-perks/v1/currentpage";
pub const SELECTION: &str = "/lol-champ-select/v1/session/my-selection";

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: i32,
    pub name: String,
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub page: Option<Page>,
    pub spells: Option<[u32; 2]>,
}

pub fn pages(data: &Value) -> Vec<Page> {
    data.as_array()
        .into_iter()
        .flatten()
        .filter(|v| v["isValid"] == true && v["isTemporary"] != true)
        .filter_map(|v| {
            let page: Page = serde_json::from_value(v.clone()).ok()?;
            (page.id > 0 && !page.name.trim().is_empty()).then_some(page)
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slot {
    Runes,
    Spells,
}
#[derive(Default)]
pub struct Tracker {
    game: u64,
    handled: HashSet<(u32, Slot)>,
}
impl Tracker {
    pub fn claim(&mut self, game: u64, champion: u32, slot: Slot) -> bool {
        if self.game != game {
            self.game = game;
            self.handled.clear();
        }
        self.handled.insert((champion, slot))
    }
}

pub fn locked<'a>(c: &'a Config, s: &Value) -> Option<(u64, u32, &'a Profile)> {
    if !matches!(s["timer"]["phase"].as_str()?, "BAN_PICK" | "FINALIZATION") {
        return None;
    }
    let game = s["gameId"].as_u64().filter(|n| *n > 0)?;
    let me = local(s)?;
    let champion = u32::try_from(me["championId"].as_u64()?)
        .ok()
        .filter(|n| *n > 0)?;
    let role = me["assignedPosition"].as_str()?;
    if !c.roles.get(role)?.contains(&champion) {
        return None;
    }
    let confirmed = s["actions"]
        .as_array()?
        .iter()
        .filter_map(Value::as_array)
        .flatten()
        .any(|a| {
            a["actorCellId"] == me["cellId"]
                && a["type"] == "pick"
                && a["completed"] == true
                && a["championId"] == champion
        });
    if !confirmed {
        return None;
    }
    Some((
        game,
        champion,
        c.profiles.get(&format!("{role}/{champion}"))?,
    ))
}
pub fn pair(me: &Value) -> Option<[u32; 2]> {
    Some([
        u32::try_from(me["spell1Id"].as_u64()?).ok()?,
        u32::try_from(me["spell2Id"].as_u64()?).ok()?,
    ])
}
pub fn valid_spells(pair: [u32; 2], role: &str, inventory: &Value) -> bool {
    let Some(ids) = inventory["spells"].as_array() else {
        return false;
    };
    pair[0] != pair[1]
        && (role != "jungle" || pair.contains(&11))
        && pair
            .iter()
            .all(|id| [1, 3, 4, 6, 7, 11, 12, 14, 21].contains(id) && ids.iter().any(|x| x == id))
}
