//! elenctic's release, as `elenctic version` reports it. Its floor admits it
//! by the rule of [`zetesis_validation::release`].

use zetesis_validation::release::Release;

/// The release `report`, the output of `elenctic version`, names after
/// elenctic's name, when the report names `clingo` as the clingo elenctic
/// embeds.
pub(crate) fn reported_release(report: &str, clingo: &str) -> Option<Release> {
    let (release, _) = report.strip_prefix("elenctic ")?.split_once(' ')?;
    if report.contains(&format!("clingo {clingo} ")) {
        release.parse().ok()
    } else {
        None
    }
}
