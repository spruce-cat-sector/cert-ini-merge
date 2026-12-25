use std::{collections::BTreeMap, env, fs};

fn main() {
    let path = env::var("TLS_INI").unwrap_or_else(|_| "certs.ini".into());
    let cap: usize = env::var("MAX_LINES").ok().and_then(|v| v.parse().ok()).unwrap_or(50);
    let mut map = BTreeMap::new();
    for line in fs::read_to_string(path).unwrap_or_default().lines().take(cap) {
        if let Some((k, v)) = line.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    println!("{:?}", map);
}
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
