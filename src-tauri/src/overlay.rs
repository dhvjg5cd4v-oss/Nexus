use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Manual,
    Always,
    Game,
    Outside,
    Selection,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Options {
    pub detached: Vec<String>,
    pub background: String,
    pub foreground: String,
    pub daily_wins: u16,
    pub daily_lp: u16,
    pub period: u8,
    pub mode: Mode,
    pub width: u16,
    pub font: u8,
    pub opacity: u8,
    pub color: String,
    pub transparent: bool,
    pub locked: bool,
    pub passthrough: bool,
    pub streamer: bool,
    pub alias: String,
    pub widgets: Vec<String>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            detached: vec![],
            background: "#0c111b".into(),
            foreground: "#f5f8ff".into(),
            daily_wins: 3,
            daily_lp: 50,
            period: 7,
            mode: Mode::Manual,
            width: 360,
            font: 14,
            opacity: 94,
            color: "#71e3c1".into(),
            transparent: false,
            locked: false,
            passthrough: false,
            streamer: false,
            alias: String::new(),
            widgets: [
                "profile", "rank", "history", "streak", "session", "goal", "live", "chart", "daily",
            ]
            .map(String::from)
            .to_vec(),
        }
    }
}
impl Options {
    pub fn display_name<'a>(&'a self, real: &'a str) -> &'a str {
        if !self.streamer {
            real
        } else if self.alias.trim().is_empty() {
            "Jogador"
        } else {
            self.alias.trim()
        }
    }
    pub fn movable(&self) -> bool {
        !self.locked && !self.passthrough
    }
}
#[derive(Default)]
pub struct Visibility {
    rule: Option<(Mode, bool)>,
    visible: bool,
}
impl Visibility {
    pub fn update(&mut self, mode: Mode, phase: &str, online: bool, toggle: bool) -> bool {
        let playing = matches!(phase, "GameStart" | "InProgress" | "Reconnect");
        let enabled = match mode {
            Mode::Manual => false,
            Mode::Always => true,
            Mode::Game => online && playing,
            Mode::Outside => online && !playing,
            Mode::Selection => online && phase == "ChampSelect",
        };
        if self.rule != Some((mode, enabled)) {
            self.rule = Some((mode, enabled));
            self.visible = enabled;
        }
        if toggle {
            self.visible = !self.visible;
        }
        self.visible
    }
}

impl Options {
    // Keep identifiers, loadouts and full match reports out of the overlay.
    pub fn payload(&self, p: &crate::progress::Progress) -> serde_json::Value {
        use serde_json::json;
        let queues: Vec<_> = p
            .queues
            .iter()
            .map(|q| {
                let games: Vec<_> = q
                    .games
                    .iter()
                    .take(10)
                    .map(|g| json!({"win":g.win}))
                    .collect();
                json!({
                    "tier":q.tier,"division":q.division,"lp":q.lp,"delta":q.delta,"partial_lp":q.partial_lp,
                    "wins":q.wins,"losses":q.losses,"streak":q.streak,"ongoing":q.ongoing,
                    "series": if self.widgets.iter().any(|w|w=="chart"){q.series.as_slice()}else{&[]},
                    "points":q.points,"goal":q.goal,"games":games
                })
            })
            .collect();
        json!({
            "name":self.display_name(&p.name),"icon":if self.streamer{None}else{p.icon},
            "queues":queues,"live":p.live
        })
    }
}

// Stable order: SQLite slot 1 belongs to the original combined panel.
pub const WIDGETS: [&str; 9] = [
    "profile", "rank", "history", "streak", "session", "goal", "live", "chart", "daily",
];
pub fn slot(label: &str) -> Option<usize> {
    if label == "progress" {
        return Some(1);
    }
    let name = label.strip_prefix("widget-")?;
    WIDGETS.iter().position(|&v| v == name).map(|n| n + 2)
}
impl Options {
    pub fn panels(&self) -> Vec<(String, Vec<String>)> {
        let mut grouped = vec![];
        let mut panels = vec![];
        for widget in WIDGETS {
            if !self.widgets.iter().any(|w| w == widget) {
                continue;
            }
            if self.detached.iter().any(|w| w == widget) {
                panels.push((format!("widget-{widget}"), vec![widget.to_owned()]));
            } else {
                grouped.push(widget.to_owned())
            }
        }
        if !grouped.is_empty() {
            panels.insert(0, ("progress".into(), grouped))
        }
        panels
    }
}
