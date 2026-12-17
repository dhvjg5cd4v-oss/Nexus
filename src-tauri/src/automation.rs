use crate::Config;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};
#[derive(Default)]
pub struct Engine {
    pub loadouts: crate::loadout::Tracker,
    started: Option<(u64, u64, Kind, Instant)>,
    ready: Option<Instant>,
    sent: bool,
    game: u64,
    hover: Option<(u64, u32)>,
    actions: HashSet<(u64, Kind)>,
}
pub const ACCEPT: &str = "/lol-matchmaking/v1/ready-check/accept";
pub fn local(s: &Value) -> Option<&Value> {
    let id = s["localPlayerCellId"].as_u64()?;
    s["myTeam"].as_array()?.iter().find(|p| p["cellId"] == id)
}
impl Engine {
    pub fn turn_ready(&mut self, c: &Config, game: u64, id: u64, kind: Kind, now: Instant) -> bool {
        let delay = match kind {
            Kind::Hover => return true,
            Kind::Pick => c.pick_delay,
            Kind::Ban => c.ban_delay,
        };
        let since = match self.started {
            Some((g, a, k, t)) if (g, a, k) == (game, id, kind) => t,
            _ => {
                self.started = Some((game, id, kind, now));
                now
            }
        };
        now.saturating_duration_since(since) >= Duration::from_millis(delay.min(10000))
    }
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
    pub fn ban_sent(&self, game: u64, id: u64) -> bool {
        self.game == game && self.actions.contains(&(id, Kind::Ban))
    }
    pub fn draft(&mut self, c: &Config, s: &Value, available: &[u32]) -> Option<(String, Value)> {
        let (game, id, kind, selected) = turn(c, s)?;
        if self.game != game {
            self.game = game;
            self.actions.clear();
            self.hover = None;
        }
        let me = local(s)?;
        let role = me["assignedPosition"].as_str()?;
        let mut excluded = HashSet::new();
        let intent = champ_id(&me["championPickIntent"])?;
        let choices = if kind == Kind::Ban {
            for ally in s["myTeam"].as_array()? {
                excluded.insert(champ_id(&ally["championPickIntent"])?);
                excluded.insert(champ_id(&ally["championId"])?);
            }
            if let Some((_, champ)) = self.hover {
                excluded.insert(champ);
            }
            c.bans.get(role)?
        } else {
            // The client can echo our hover on the action or the player.
            let current = champ_id(&me["championId"])?;
            if [intent, selected, current]
                .into_iter()
                .any(|x| x != 0 && self.hover != Some((id, x)))
            {
                return None;
            }
            c.roles.get(role)?
        };
        let champ = *choices
            .iter()
            .find(|&&x| x > 0 && available.contains(&x) && !excluded.contains(&x))?;
        if !self.actions.insert((id, kind)) {
            return None;
        }
        if kind == Kind::Hover {
            self.hover = Some((id, champ));
        }
        Some((
            format!("/lol-champ-select/v1/session/actions/{id}"),
            json!({"championId":champ,"completed":kind!=Kind::Hover}),
        ))
    }
}
fn champ_id(v: &Value) -> Option<u32> {
    u32::try_from(v.as_u64()?).ok()
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Hover,
    Pick,
    Ban,
}

pub fn turn(c: &Config, s: &Value) -> Option<(u64, u64, Kind, u32)> {
    let game = s["gameId"].as_u64().filter(|g| *g != 0)?;
    let me = local(s)?;
    let phase = s["timer"]["phase"].as_str()?;
    for group in s["actions"].as_array()? {
        for a in group.as_array()? {
            if a["actorCellId"] != me["cellId"] || a["completed"] != false {
                continue;
            }
            let kind = match (phase, a["type"].as_str()?, a["isInProgress"].as_bool()?) {
                ("PLANNING", "pick", _) if c.pre_pick => Kind::Hover,
                ("BAN_PICK", "pick", true) if c.auto_pick => Kind::Pick,
                ("BAN_PICK" | "BAN" | "BANNING", "ban", true) if c.auto_ban => Kind::Ban,
                _ => continue,
            };
            let selected = champ_id(&a["championId"])?;
            let id = a["id"].as_u64()?;
            if selected != 0 && kind != Kind::Pick {
                return None;
            }
            return Some((game, id, kind, selected));
        }
    }
    None
}

// Use the current selection grid when neither ban-list endpoint has candidates.
pub fn grid_bans(grid: &Value) -> Vec<u32> {
    grid.as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let status = &row["selectionStatus"];
            if row["disabled"] != false
                || [
                    "isBanned",
                    "pickedByOtherOrBanned",
                    "pickIntented",
                    "selectedByMe",
                    "banIntented",
                ]
                .iter()
                .any(|k| status[*k] != false)
            {
                return None;
            }
            champ_id(&row["id"]).filter(|id| *id > 0)
        })
        .collect()
}
