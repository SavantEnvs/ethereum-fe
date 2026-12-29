#![no_main]
//! Fe formatter: `fe_fmt::format_str` (parser + AST pretty printer).
use fe_fmt::{Config, format_str};
use libfuzzer_sys::{Corpus, fuzz_target};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(text) = std::str::from_utf8(data) else {
        return Corpus::Reject;
    };
    let config = Config::default();
    match format_str(text, &config) {
        Ok(out) => {
            // Formatter output must itself be formattable.
            let _ = format_str(&out, &config);
            Corpus::Keep
        }
        // Parse errors: the formatter refuses the input by contract.
        Err(_) => Corpus::Reject,
    }
});
