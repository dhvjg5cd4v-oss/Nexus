use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Serialize)]
pub struct Draft {
    pub allies: Vec<u32>,
    pub enemies: Vec<u32>,
    pub mine: usize,
    pub locked: bool,
    pub available: Option<Vec<u32>>,
    #[serde(skip)]
    blocked: Vec<u32>,
}

fn id(v: &Value) -> u32 {
    v.as_u64()
        .and_then(|n| n.try_into().ok())
        .unwrap_or_default()
}

impl Draft {
    pub fn read(s: &Value) -> Option<Self> {
        let cell = s["localPlayerCellId"].as_u64()?;
        let team = s["myTeam"].as_array()?;
        if team.len() > 5 {
            return None;
        }
        let mine = team
            .iter()
            .position(|p| p["cellId"].as_u64() == Some(cell))?;
        let allies: Vec<_> = team
            .iter()
            .map(|p| match id(&p["championId"]) {
                0 => id(&p["championPickIntent"]),
                n => n,
            })
            .collect();
        let enemies: Vec<_> = s["theirTeam"]
            .as_array()
            .into_iter()
            .flatten()
            .take(5)
            .map(|p| id(&p["championId"]))
            .collect();
        let mut blocked: Vec<_> = ["myTeamBans", "theirTeamBans"]
            .iter()
            .flat_map(|k| s["bans"][*k].as_array().into_iter().flatten())
            .map(id)
            .collect();
        let mut locked = false;
        for a in s["actions"]
            .as_array()?
            .iter()
            .filter_map(Value::as_array)
            .flatten()
            .filter(|a| a["completed"] == true)
        {
            if a["type"] == "ban" {
                blocked.push(id(&a["championId"]))
            }
            if a["type"] == "pick" && a["actorCellId"].as_u64() == Some(cell) {
                locked = true
            }
        }
        blocked.extend(enemies.iter().copied());
        blocked.extend(
            allies
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != mine)
                .map(|(_, v)| *v),
        );
        Some(Self {
            allies,
            enemies,
            mine,
            locked,
            available: None,
            blocked,
        })
    }
    pub fn filter(&mut self, picks: &[u32], pickable: &[u32]) {
        if self.locked {
            return;
        }
        let mut result = vec![];
        for &champ in picks {
            if champ != 0
                && pickable.contains(&champ)
                && !self.blocked.contains(&champ)
                && !result.contains(&champ)
            {
                result.push(champ)
            }
        }
        self.available = Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn swapped_cell_and_visible_picks_only() {
        let s = json!({"localPlayerCellId":4,"myTeam":[{"cellId":1,"championPickIntent":99},{"cellId":4,"championId":3,"puuid":"private"}],"theirTeam":[{"championId":0,"championPickIntent":103},{"championId":64}],"actions":[[{"type":"ban","completed":true,"championId":22}]],"bans":{"theirTeamBans":[50]}});
        let mut d = Draft::read(&s).unwrap();
        assert_eq!(d.mine, 1);
        assert_eq!(d.enemies, [0, 64]);
        assert!(d.available.is_none());
        d.filter(
            &[3, 99, 64, 22, 50, 103, 103, 157],
            &[3, 99, 64, 22, 50, 103],
        );
        assert_eq!(d.available, Some(vec![3, 103]));
        assert!(!serde_json::to_string(&d).unwrap().contains("private"));
    }
    #[test]
    fn locked_or_missing() {
        assert!(Draft::read(&Value::Null).is_none());
        let mut d=Draft::read(&json!({"localPlayerCellId":0,"myTeam":[{"cellId":0}],"actions":[[{"actorCellId":0,"type":"pick","completed":true}]]})).unwrap();
        d.filter(&[3], &[3]);
        assert!(d.locked && d.available.is_none())
    }
}
