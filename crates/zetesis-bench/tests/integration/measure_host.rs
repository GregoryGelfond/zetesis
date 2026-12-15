//! The host's identity is read through `std` and bounded system tools.

use zetesis_bench::host::Host;

#[test]
fn the_host_names_its_kernel_release() {
    assert!(Host::read().kernel_release.is_some());
}

#[test]
fn the_host_names_its_memory() {
    assert!(Host::read().memory_bytes.is_some_and(|bytes| bytes > 0));
}

#[test]
fn the_host_names_its_operating_system() {
    assert!(Host::read().operating_system.is_some());
}

#[test]
fn the_host_counts_its_logical_cores() {
    assert!(Host::read().logical_cores.is_some_and(|cores| cores > 0));
}

#[test]
fn the_host_names_its_processor() {
    assert!(Host::read().processor.is_some());
}
