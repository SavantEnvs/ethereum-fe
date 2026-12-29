#![no_main]
//! `fe.toml` manifest parsing: `fe_common::config::Config::parse`, then dependency extraction.
use fe_common::config::Config;
use libfuzzer_sys::{Corpus, fuzz_target};
use std::str::FromStr;

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(text) = std::str::from_utf8(data) else {
        return Corpus::Reject;
    };
    let Ok(config) = Config::parse(text) else {
        return Corpus::Reject;
    };
    match config {
        Config::Ingot(ingot) => {
            let _ = ingot.formatted_diagnostics();
            if let Ok(base) = url::Url::from_str("file:///tmp/ingot/") {
                let _ = ingot.dependencies(&base);
            }
        }
        Config::Workspace(_) => {}
    }
    Corpus::Keep
});
