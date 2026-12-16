//! Seals of real files, for reports a test builds by hand.

use std::path::Path;

use zetesis_bench::report::Sealed;
use zetesis_validation::selected::{self, FileSeal, MAX_EXECUTABLE_BYTES};

/// The seal of this crate's manifest, a small file every test can read.
pub(crate) fn file_seal() -> FileSeal {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    selected::seal(&manifest, MAX_EXECUTABLE_BYTES).unwrap()
}

/// An executable as sealed when the run ended: the manifest, unchanged.
pub(crate) fn held() -> Sealed {
    let seal = file_seal();
    Sealed {
        after: selected::recheck(&seal),
        seal,
    }
}

/// An executable that changed after it was sealed.
pub(crate) fn changed() -> Sealed {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("executable");
    std::fs::write(&path, "before").unwrap();
    let seal = selected::seal(&path, MAX_EXECUTABLE_BYTES).unwrap();
    std::fs::write(&path, "after").unwrap();
    Sealed {
        after: selected::recheck(&seal),
        seal,
    }
}
