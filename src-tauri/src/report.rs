use crate::progress::Game;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const METRICS: [&str; 6] = ["kda", "farm", "cs_min", "damage", "gold", "vision"];

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Best {
    pub value: f64,
    pub champion: Option<u64>,
    pub date: Option<u64>,
}
pub type Records = BTreeMap<String, Best>;

pub fn improve(records: &mut Records, key: &str, candidate: Best) {
    if records
        .get(key)
        .is_none_or(|best| candidate.value > best.value)
    {
        records.insert(key.into(), candidate);
    }
}

pub fn records(games: &[Game]) -> Records {
    let mut records = Records::new();
    let mut streak = 0;
    // History is newest first. Walk forward to associate each streak with its final game.
    for g in games.iter().rev() {
        streak = if g.win { streak + 1 } else { 0 };
        let best = |value| Best {
            value,
            champion: Some(g.champion),
            date: g.date,
        };
        if streak > 0 {
            improve(&mut records, "streak", best(streak as f64));
        }
        for (key, value) in METRICS.iter().zip(g.metrics()) {
            if let Some(n) = value {
                improve(&mut records, key, best(n));
            }
        }
    }
    records
}

#[derive(Serialize, Clone, Copy, Default)]
pub struct Comparison {
    pub value: Option<f64>,
    pub average: Option<f64>,
    pub count: usize,
}

impl Game {
    fn metrics(&self) -> [Option<f64>; 6] {
        let ratio = self
            .kda
            .map(|[k, d, a]| (k as f64 + a as f64) / d.max(1) as f64);
        let farm = self.farm.map(|n| n as f64);
        let rate = farm
            .zip(self.seconds.filter(|t| *t > 0))
            .map(|(n, t)| n * 60. / t as f64);
        [
            ratio,
            farm,
            rate,
            self.damage.map(|v| v as f64),
            self.gold.map(|v| v as f64),
            self.vision.map(|v| v as f64),
        ]
    }
}
pub fn compare(games: &mut [Game]) {
    for i in 0..games.len().min(10) {
        let prior = &games[i + 1..games.len().min(i + 11)];
        let current = games[i].metrics();
        let mut rows = BTreeMap::new();
        for (index, key) in METRICS.iter().enumerate() {
            let mut count = 0;
            let mut sum = 0.;
            for game in prior {
                if let Some(n) = game.metrics()[index] {
                    sum += n;
                    count += 1;
                }
            }
            rows.insert(
                *key,
                Comparison {
                    value: current[index],
                    average: (count > 0).then(|| sum / count as f64),
                    count,
                },
            );
        }
        for (key, index) in [("damage_min", 3), ("gold_min", 4), ("vision_min", 5)] {
            let rate = |g: &Game| {
                g.metrics()[index]
                    .zip(g.seconds.filter(|t| *t > 0))
                    .map(|(v, t)| v * 60. / t as f64)
            };
            let (sum, count) = prior
                .iter()
                .filter_map(rate)
                .fold((0., 0), |(s, n), v| (s + v, n + 1));
            rows.insert(
                key,
                Comparison {
                    value: rate(&games[i]),
                    average: (count > 0).then(|| sum / count as f64),
                    count,
                },
            );
        }
        games[i].comparison = rows;
    }
}
