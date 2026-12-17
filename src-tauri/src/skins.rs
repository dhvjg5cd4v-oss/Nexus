// Só aceita IDs presentes na lista do cliente, com confirmação explícita de posse.
use serde_json::{json, Value};
pub fn selection(list: &Value, champ: u32, id: u32) -> Option<Value> {
    if champ == 0 || id / 1000 != champ {
        return None;
    }
    for item in list.as_array()? {
        if item["championId"] != champ || item["ownership"]["owned"] != true {
            continue;
        }
        if item["id"] == id
            || item["chromas"].as_array().is_some_and(|xs| {
                xs.iter()
                    .any(|x| x["id"] == id && x["ownership"]["owned"] == true)
            })
        {
            return Some(json!({"selectedSkinId":id}));
        }
    }
    None
}
