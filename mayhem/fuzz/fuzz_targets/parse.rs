#![no_main]
//! Fe lexer + recovering parser: `fe_parser::parse_source_file` in both recovery modes.
use fe_parser::{RecoveryMode, SyntaxNode, parse_source_file};
use libfuzzer_sys::{Corpus, fuzz_target};

fuzz_target!(|data: &[u8]| -> Corpus {
    // The API takes &str; non-UTF-8 is not a valid Fe source file.
    let Ok(text) = std::str::from_utf8(data) else {
        return Corpus::Reject;
    };
    for mode in [RecoveryMode::Recover, RecoveryMode::NoRecover] {
        let (green, errors) = parse_source_file(text, mode);
        for e in &errors {
            let _ = (e.msg(), e.label(), e.range());
        }
        let root = SyntaxNode::new_root(green);
        // The tree must cover the whole input losslessly.
        assert_eq!(root.text().to_string(), text);
        let _ = root.descendants().count();
    }
    Corpus::Keep
});
