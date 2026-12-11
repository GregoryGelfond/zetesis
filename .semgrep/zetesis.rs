// Fixtures for .semgrep/zetesis.yml: `semgrep scan --test .semgrep`.

use std::cell::Cell;
use std::sync::atomic::AtomicU64;
use std::sync::{LazyLock, Mutex, OnceLock};

// ruleid: zetesis-global-mutable-state
static COUNTER: AtomicU64 = AtomicU64::new(0);

// ruleid: zetesis-global-mutable-state
static LOG: Mutex<Vec<u64>> = Mutex::new(Vec::new());

// ruleid: zetesis-global-mutable-state
static TABLE: OnceLock<Vec<u64>> = OnceLock::new();

// ruleid: zetesis-global-mutable-state
static mut RAW: u64 = 0;

// ruleid: zetesis-global-mutable-state
thread_local! {
    static LOCAL: Cell<u64> = const { Cell::new(0) };
}

// A lazily built value that holds counters is shared mutable state.
// ruleid: zetesis-global-mutable-state
static HITS: LazyLock<Mutex<u64>> = LazyLock::new(|| Mutex::new(0));

// A compiled regular expression is an immutable cache.
// ok: zetesis-global-mutable-state
static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new("[0-9]+").expect("a valid pattern"));

// ok: zetesis-global-mutable-state
static NAMES: [&str; 2] = ["a", "b"];

// ruleid: zetesis-meter-charge-changed
fn search(meter: &mut Meter, reader: &mut Reader) -> Result<(), Error> {
    meter.charge()?;
    meter.tick()?;
    meter.absorb(3)?;
    meter.refund();
    Ok(())
}

// A charge under a condition: the whole function is the finding, so moving
// a charge under a guard changes it (see the baseline check in the header).
// ruleid: zetesis-meter-charge-changed
fn guarded(meter: &mut Meter, needed: bool) -> Result<(), Error> {
    if needed {
        meter.charge()?;
    }
    Ok(())
}

// `bounded` records the work its callback reports.
// ruleid: zetesis-meter-charge-changed
fn copy_reserved<Q: Quota>(work: &mut Meter<'_, Q>) -> Result<(), Failure> {
    work.bounded(1, || ((), 1))?;
    Ok(())
}

// ok: zetesis-meter-charge-changed
fn inspect(meter: &Meter, reader: &mut Reader) -> u64 {
    reader.charged_bytes();
    meter.limit()
}

fn values(input: Option<u64>, other: Option<u64>) -> u64 {
    // ruleid: zetesis-unwrap-without-message
    let first = input.unwrap();
    // ruleid: zetesis-unwrap-without-message
    let second = other.expect("");
    // ok: zetesis-unwrap-without-message
    let third = other.expect("the caller supplies a value");
    first + second + third
}

#[cfg(test)]
mod tests {
    fn checked(input: Option<u64>) -> u64 {
        // ok: zetesis-unwrap-without-message
        input.unwrap()
    }
}

fn report(value: u64) {
    // ruleid: zetesis-profiling-marker
    dbg!(value);
    // ruleid: zetesis-profiling-marker
    eprintln!("phase took {value}");
    // ok: zetesis-profiling-marker
    write_statistics(value);
}

// A probe that prints nothing is still a marker.
fn probed() -> bool {
    // ruleid: zetesis-profiling-marker
    std::env::var_os("ZETESIS_PROBE").is_some()
}

// ruleid: zetesis-exported-struct-changed
pub struct Statistics {
    pub visited: u64,
    hidden: u64,
}

// A private field still decides how consumers construct the struct.
// ruleid: zetesis-exported-struct-changed
pub struct Opaque {
    hidden: u64,
}

// ruleid: zetesis-exported-struct-changed
pub struct BackendParser;

// ruleid: zetesis-exported-struct-changed
pub struct Width(pub u32, u16);

// ok: zetesis-exported-struct-changed
pub(crate) struct Budget {
    pub(crate) remaining: u64,
}

// ok: zetesis-exported-struct-changed
struct Scratch {
    rows: Vec<u64>,
}
