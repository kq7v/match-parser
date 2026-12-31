use std::{collections::HashMap, sync::LazyLock};

type Names = HashMap<u32, String>;

static HEROES: LazyLock<Names> = LazyLock::new(|| load(include_str!("../data/heroes.json")));
static ITEMS: LazyLock<Names> = LazyLock::new(|| load(include_str!("../data/items.json")));

fn load(json: &str) -> Names {
    serde_json::from_str(json).expect("invalid embedded catalog")
}

fn find_ids(names: &Names, wanted: &str) -> Vec<u32> {
    let mut ids = Vec::new();

    for (id, name) in names {
        if name.eq_ignore_ascii_case(wanted) {
            ids.push(*id);
        }
    }

    ids
}

pub fn hero_name(id: u32) -> String {
    match HEROES.get(&id) {
        Some(name) => name.clone(),
        None => format!("Hero #{id}"),
    }
}

pub fn item_name(id: u32) -> String {
    match ITEMS.get(&id) {
        Some(name) => name.clone(),
        None => format!("Item #{id}"),
    }
}

pub fn hero_id(name: &str) -> Option<u32> {
    find_ids(&HEROES, name).first().copied()
}

pub fn item_ids(name: &str) -> Vec<u32> {
    find_ids(&ITEMS, name)
}
