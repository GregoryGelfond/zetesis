// Fixtures for .semgrep/zetesis.yml:
// `semgrep scan --test --config .semgrep/zetesis.yml .semgrep/zetesis.rs`.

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

// One function per charging operation, so that dropping any one from the
// rule fails its fixture.
// ruleid: zetesis-meter-charge-changed
fn charges(meter: &mut Meter) -> Result<(), Error> {
    meter.charge()?;
    Ok(())
}

// ruleid: zetesis-meter-charge-changed
fn ticks(meter: &mut Meter) -> Result<(), Error> {
    meter.tick()?;
    Ok(())
}

// ruleid: zetesis-meter-charge-changed
fn ticks_within(meter: &mut Meter, remaining: &mut u64) -> Result<bool, Error> {
    meter.tick_within(remaining)
}

// ruleid: zetesis-meter-charge-changed
fn absorbs(meter: &mut Meter) -> Result<(), Error> {
    meter.absorb(3)?;
    Ok(())
}

// ruleid: zetesis-meter-charge-changed
fn refunds(meter: &mut Meter) {
    meter.refund();
}

// ruleid: zetesis-meter-charge-changed
fn receipt(recorded: u64, count: u128) -> Result<u64, Error> {
    Meter::charge_receipt(recorded, count)
}

// The reservation commits the work its callback reports.
// ruleid: zetesis-meter-charge-changed
fn with_reservation(quota: &mut Quota) -> Result<(), Error> {
    Meter::under_reservation(quota, |meter| run(meter))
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

    // ok: zetesis-global-mutable-state
    thread_local! {
        static SEEN: Cell<u64> = const { Cell::new(0) };
    }

    // ok: zetesis-meter-charge-changed
    fn charged(meter: &mut Meter) {
        meter.charge().expect("a test budget");
    }

    fn traced(value: u64) {
        // ok: zetesis-profiling-marker
        eprintln!("{value}");
    }

    // ok: zetesis-exported-struct-changed
    pub struct Probe {
        pub value: u64,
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

// A generic default with parentheses ends at the struct's closing brace,
// not at a later one; the method below is outside the finding.
// ruleid: zetesis-exported-struct-changed
pub struct Entry<S = ()> {
    pub state: S,
}

impl<S> Entry<S> {
    // ok: zetesis-exported-struct-changed
    pub fn prefer(&self) -> bool {
        true
    }
}

// A struct declared by a macro.
macro_rules! coordinate {
    ($name:ident) => {
        // ruleid: zetesis-exported-struct-changed
        pub struct $name {
            pub value: u64,
        }
    };
}

// ok: zetesis-exported-struct-changed
pub(crate) struct Budget {
    pub(crate) remaining: u64,
}

// ok: zetesis-exported-struct-changed
struct Scratch {
    rows: Vec<u64>,
}
