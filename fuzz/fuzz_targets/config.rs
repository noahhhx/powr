#![no_main]
#![allow(dead_code)]

use libfuzzer_sys::fuzz_target;

// powr is binary-only, so include the parsing modules directly.
#[path = "../../src/colour.rs"]
mod colour;
#[path = "../../src/config.rs"]
mod config;
#[path = "../../src/power.rs"]
mod power;

fuzz_target!(|data: &[u8]| {
    let Ok(s) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(cfg) = toml::from_str::<config::AppConfig>(s) {
        let out = toml::to_string(&cfg).expect("serialize parsed config");
        toml::from_str::<config::AppConfig>(&out).expect("round-trip reparse");
    }
});
