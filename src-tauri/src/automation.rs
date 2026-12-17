use crate::Config;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};
#[derive(Default)]
pub struct Engine {
    ready: Option<Instant>,
    sent: bool,
    game: u64,
    actions: HashSet<(u64, bool)>,
}
pub const ACCEPT: &str = "/lol-matchmaking/v1/ready-check/accept";
pub fn local(s: &Value) -> Option<&Value> {
    let id = s["localPlayerCellId"].as_u64()?;
    s["myTeam"].as_array()?.iter().find(|p| p["cellId"] == id)
}
impl Engine {
    pub fn accept(&mut self, c: &Config, phase: &str, pending: bool, now: Instant) -> bool {
        if phase != "ReadyCheck" {
            self.ready = None;
            self.sent = false;
            return false;
        }
        let start = *self.ready.get_or_insert(now);
        if c.accept
            && pending
            && !self.sent
            && now.duration_since(start) >= Duration::from_millis(c.delay.min(10000))
        {
            self.sent = true;
            return true;
        }
        false
    }
    pub fn draft(&mut self, c: &Config, s: &Value, available: &[u32]) -> Option<(String, Value)> {
        let player = local(s)?;
        let game = s["gameId"].as_u64()?;
        if self.game != game {
            self.game = game;
            self.actions.clear()
        }
        let action = s["actions"]
            .as_array()?
            .iter()
            .filter_map(Value::as_array)
            .flatten()
            .find(|a| {
                a["actorCellId"] == player["cellId"]
                    && a["type"] == "pick"
                    && a["completed"] == false
                    && a["isInProgress"] == true
            })?;
        let id = action["id"].as_u64()?;
        let selected = u32::try_from(action["championId"].as_u64()?).ok()?;
        let lock = selected != 0;
        let champ = if lock {
            if !c.lock || !available.contains(&selected) {
                return None;
            }
            selected
        } else {
            if !c.pick || player["championId"] != 0 {
                return None;
            }
            *c.roles
                .get(player["assignedPosition"].as_str()?)?
                .iter()
                .find(|x| available.contains(x))?
        };
        if !self.actions.insert((id, lock)) {
            return None;
        }
        Some((
            format!("/lol-champ-select/v1/session/actions/{id}"),
            json!({"championId":champ,"completed":lock}),
        ))
    }
}
