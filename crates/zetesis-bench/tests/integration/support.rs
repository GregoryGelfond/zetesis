//! Set-up shared by the tests of the integration binary.

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) mod measure;
pub(crate) mod table;
