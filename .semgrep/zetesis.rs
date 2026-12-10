// Fixtures for .semgrep/zetesis.yml: `semgrep scan --test .semgrep`.

use std::cell::Cell;
use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, OnceLock};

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

// ok: zetesis-global-mutable-state
static NAMES: [&str; 2] = ["a", "b"];

fn search(meter: &mut Meter, reader: &mut Reader) -> Result<(), Error> {
    // ruleid: zetesis-meter-charge-changed
    meter.charge()?;
    // ruleid: zetesis-meter-charge-changed
    meter.tick()?;
    // ruleid: zetesis-meter-charge-changed
    meter.absorb(3)?;
    // ruleid: zetesis-meter-charge-changed
    meter.refund();
    // ok: zetesis-meter-charge-changed
    let limit = meter.limit();
    // ok: zetesis-meter-charge-changed
    reader.charged_bytes();
    Ok(())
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

// ruleid: zetesis-public-struct-field
pub struct Statistics {
    pub visited: u64,
    hidden: u64,
}

// ok: zetesis-public-struct-field
pub struct Opaque {
    hidden: u64,
}
