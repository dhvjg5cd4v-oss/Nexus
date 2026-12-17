use crate::Status;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

fn owned(item: &Value) -> bool {
    item["ownership"]["owned"] == true && item["disabled"] != true && item["unlocked"] != false
}

// Both the parent skin and its selected child must be explicitly owned.
pub fn selection(list: &Value, champ: u32, id: u32) -> Option<Value> {
    if champ == 0 || id / 1000 != champ {
        return None;
    }
    for item in list.as_array()? {
        if item["championId"] != champ || !owned(item) {
            continue;
        }
        if item["id"] == id
            || ["childSkins", "chromas"].iter().any(|key| {
                item[*key].as_array().is_some_and(|xs| {
                    xs.iter().any(|x| {
                        x["id"] == id
                            && owned(x)
                            && (x["championId"].is_null() || x["championId"] == champ)
                            && (x["parentSkinId"].is_null() || x["parentSkinId"] == item["id"])
                    })
                })
            })
        {
            return Some(json!({"selectedSkinId":id}));
        }
    }
    None
}

/// A temporary license must be reported by the current LCU session, never
/// inferred from the public catalog, the user's preference or a boost flag.
pub fn active_rental(list: &Value, champ: u32, id: u32) -> bool {
    champ != 0
        && id / 1000 == champ
        && list.as_array().is_some_and(|items| {
            items.iter().any(|item| {
                item["id"] == id
                    && item["championId"] == champ
                    && item["disabled"] == false
                    && item["unlocked"] == true
                    && item["ownership"]["rental"]["rented"] == true
            })
        })
}

pub fn rental_selection(list: &Value, pickable: &Value, champ: u32, id: u32) -> Option<Value> {
    if !active_rental(list, champ, id) || !pickable.as_array()?.iter().any(|x| x == id) {
        return None;
    }
    Some(json!({"selectedSkinId":id}))
}

#[derive(Default)]
pub struct Tracker {
    game: Option<u64>,
    champion: u32,
    last: u32,
    attempted: bool,
    pending: Option<(u32, Instant)>,
    retry: Option<Instant>,
    pub note: String,
}

impl Tracker {
    // Never continuously enforce the preference. Keep later user changes.
    pub fn observe(&mut self, s: &Status) {
        if self.game != s.game || self.champion != s.champion {
            *self = Self {
                game: s.game,
                champion: s.champion,
                ..Default::default()
            };
        }
        if s.skin == 0 {
            return;
        }
        if let Some((id, start)) = self.pending {
            if s.skin == id {
                self.note = format!("Cliente confirmou a skin #{id}");
                self.pending = None;
            } else if start.elapsed() >= Duration::from_secs(5) {
                self.note =
                    format!("O cliente não confirmou a skin #{id}. Confira a seleção no LoL.");
                self.pending = None;
            }
        } else if self.last != 0 && self.last != s.skin {
            self.attempted = true;
            self.note = "Seleção alterada no cliente. Escolha atual mantida.".into();
        }
        self.last = s.skin;
    }
    pub fn auto(&mut self, preferred: u32) -> Option<u32> {
        if self.attempted
            || self.game.is_none()
            || self.last == 0
            || self.retry.is_some_and(|t| Instant::now() < t)
        {
            return None;
        }
        if self.last == preferred {
            self.attempted = true;
            self.note = "Preferida já selecionada no cliente".into();
            return None;
        }
        Some(preferred)
    }
    pub fn wait(&mut self, reason: &str) {
        self.note = reason.into();
        self.retry = Some(Instant::now() + Duration::from_secs(2));
    }
    pub fn stop(&mut self, reason: &str) {
        self.attempted = true;
        self.pending = None;
        self.note = reason.into();
    }
    pub fn sent(&mut self, id: u32) {
        self.attempted = true;
        self.note = format!("Aguardando confirmação da skin #{id} pelo cliente");
        self.pending = Some((id, Instant::now()));
    }
}
