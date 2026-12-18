use crate::Status;
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub ready: bool,
    pub select: bool,
    pub pick: bool,
    pub end: bool,
}
impl Options {
    pub fn notice(&self, old: &Status, new: &Status) -> Option<&'static str> {
        if !new.online {
            return None;
        }
        if self.pick && new.pick_turn && (!old.pick_turn || new.game != old.game) {
            return Some("É a sua vez de escolher o campeão.");
        }
        if old.phase == new.phase {
            return None;
        }
        match new.phase.as_str() {
            "ReadyCheck" if self.ready => Some("Partida encontrada."),
            "ChampSelect" if self.select => Some("A seleção de campeões começou."),
            "EndOfGame" if self.end => Some("Partida encerrada. Confira o resumo em Progresso."),
            _ => None,
        }
    }
}
