#![no_main]
//! Fe frontend: parse -> HIR lowering -> name resolution, type checking and diagnostics for one standalone
//! file (with the builtin core/std ingots), through `fe_hir::test_db::HirAnalysisTestDb`.
use fe_hir::lower::map_file_to_mod;
use fe_hir::test_db::{HirAnalysisTestDb, format_diagnostics};
use libfuzzer_sys::{Corpus, fuzz_target};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(text) = std::str::from_utf8(data) else {
        return Corpus::Reject;
    };
    // A fresh database per input: nothing is kept between iterations.
    let mut db = HirAnalysisTestDb::default();
    let file = db.new_stand_alone("fuzz.fe".into(), text);
    let top_mod = map_file_to_mod(&db, file);
    let diags = db.run_on_top_mod(top_mod);
    let _ = format_diagnostics(&db, &diags);
    Corpus::Keep
});
