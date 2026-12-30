use std::sync::OnceLock;
use std::env;
use std::collections::HashMap;

pub static USERS: OnceLock<Vec<i64>> = OnceLock::new();
pub static NICKNAMES: OnceLock<Vec<String>> = OnceLock::new();

pub fn set_users() -> &'static Vec<i64> {
    USERS.get_or_init(|| {
        let raw = env::var("BOBERT_USERS").expect("BOBERT_USERS not set in environment");
        raw.split(',')
            .map(|s| s.trim().parse().expect("Invalid number in USERS"))
            .collect()
    })
}

pub fn set_nicknames() -> &'static Vec<String> {
    NICKNAMES.get_or_init(|| {
        // dotenv().ok();
        let raw = env::var("BOBERT_NICKNAMES").expect("BOBERT_NICKNAMES not set in environment");
        raw.split(',')
            .map(|s| s.trim().to_string())
            .collect()
    })
}

pub fn get_nickname(users: Vec<i64>, user_id: i64) -> &'static str {
    let subsystems_map: HashMap<i64, &'static str> = HashMap::from([
        (228,  "Боберт"),
        (1488, "Ежедневный отчёт"),
    ]);
    if let Some(index) = users.iter().position(|&id| id == user_id) {
        &set_nicknames()[index]
    } else {
        subsystems_map.get(&user_id).map_or("N/A", |v| v)
    }   
}