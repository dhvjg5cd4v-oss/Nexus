use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Source {
    pub game: u64,
    pub player: Option<u64>,
    champion: u64,
    team: Option<u64>,
}
fn player_id(p: &Value) -> Option<u64> {
    p["participantId"]
        .as_u64()
        .filter(|id| (1..=10).contains(id))
}
impl Source {
    pub fn new(g: &Value, p: &Value) -> Self {
        Self {
            game: g["gameId"].as_u64().unwrap_or_default(),
            player: player_id(p),
            champion: p["championId"].as_u64().unwrap_or_default(),
            team: p["teamId"].as_u64(),
        }
    }
    pub fn resolve(&self, g: &Value, account: &str) -> Option<(u64, Details)> {
        if self.game == 0 || g["gameId"] != self.game || account.is_empty() {
            return None;
        }
        let identities = g["participantIdentities"].as_array();
        let matched = identities
            .and_then(|ids| ids.iter().find(|i| i["player"]["puuid"] == account))
            .and_then(player_id);
        let id = matched.or(self.player)?;
        if matched.is_none()
            && identities.is_some_and(|ids| {
                ids.iter().any(|i| {
                    i["participantId"] == id
                        && i["player"]["puuid"].as_str().is_some_and(|v| !v.is_empty())
                })
            })
        {
            return None;
        }
        let p = g["participants"]
            .as_array()?
            .iter()
            .find(|p| p["participantId"] == id)?;
        if p["championId"] != self.champion
            || (matched.is_none() && self.team.is_none_or(|t| p["teamId"] != t))
        {
            return None;
        }
        Some((id, Details::new(g, p)))
    }
}
#[derive(Clone, Serialize, Default, PartialEq, Debug)]
pub struct Details {
    pub enemies: Vec<u32>,
    pub farm: [Option<u64>; 3],
}
impl Details {
    pub fn new(g: &Value, p: &Value) -> Self {
        let mut result = Self::default();
        let other = match p["teamId"].as_u64() {
            Some(100) => 200,
            Some(200) => 100,
            _ => return result,
        };
        for enemy in g["participants"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|v| v["teamId"] == other)
        {
            if let Some(id) = enemy["championId"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|&n| n > 0)
            {
                if !result.enemies.contains(&id) {
                    result.enemies.push(id)
                }
            }
        }
        if result.enemies.len() != 5 {
            result.enemies.clear()
        }
        result
    }
    pub fn timeline(&mut self, t: &Value, id: u64) {
        let key = id.to_string();
        for frame in t["frames"].as_array().into_iter().flatten() {
            let Some(ms) = frame["timestamp"].as_u64() else {
                continue;
            };
            let Some(i) = [600000, 1200000, 1800000]
                .iter()
                .position(|&target| ms.abs_diff(target) <= 5000)
            else {
                continue;
            };
            let f = &frame["participantFrames"][&key];
            if f["participantId"] != id {
                continue;
            }
            if let Some(cs) = f["minionsKilled"]
                .as_u64()
                .zip(f["jungleMinionsKilled"].as_u64())
                .and_then(|(a, b)| a.checked_add(b))
            {
                self.farm[i] = Some(cs);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn milestones_need_both_counts_and_correct_player() {
        let mut d = Details::default();
        let frame = |ms, id, neutral: Value| json!({"timestamp":ms,"participantFrames":{"2":{"participantId":id,"minionsKilled":75,"jungleMinionsKilled":neutral}}});
        d.timeline(&json!({"frames":[frame(600370,2,json!(4)),frame(1200000,2,Value::Null),frame(1800000,1,json!(5)),frame(1680000,2,json!(3))]}),2);
        assert_eq!(d.farm, [Some(79), None, None]);
    }
    #[test]
    fn compact_history_resolves_only_matching_game_and_player() {
        let source = Source::new(
            &json!({"gameId":99}),
            &json!({"participantId":0,"championId":103}),
        );
        let mut g = json!({"gameId":99,"participantIdentities":[{"player":{"puuid":"me"},"participantId":6}],"participants":[{"participantId":6,"championId":103,"teamId":200},{"championId":99,"teamId":200}]});
        for n in 1..=5 {
            g["participants"]
                .as_array_mut()
                .unwrap()
                .push(json!({"teamId":100,"championId":n}))
        }
        assert!(source.resolve(&g, "other").is_none());
        let (id, d) = source.resolve(&g, "me").unwrap();
        assert_eq!(id, 6);
        assert_eq!(d.enemies, [1, 2, 3, 4, 5]);
        g["participants"].as_array_mut().unwrap().pop();
        assert!(source.resolve(&g, "me").unwrap().1.enemies.is_empty());
        g["gameId"] = json!(100);
        assert!(source.resolve(&g, "me").is_none());
    }
    #[test]
    fn prior_rates_are_normalized_by_each_duration() {
        let game = |s| json!({"gameDuration":s,"queueId":420,"participants":[{"championId":99,"stats":{"win":true,"visionScore":20,"goldEarned":6000,"totalDamageDealtToChampions":12000}}]});
        let p = crate::progress::build(
            &json!({"puuid":"me","gameName":"test"}),
            &json!({}),
            Some(&[game(1200), game(600), game(0)]),
        )
        .unwrap();
        let c = &p.queues[0].games[0].comparison;
        assert_eq!(c["damage_min"].value, Some(600.));
        assert_eq!(c["vision_min"].average, Some(2.));
        assert_eq!(c["gold_min"].count, 1);
    }
}
