//! Authored equality-chain programs and their complete displayed families.
use super::{Workload, WorkloadLimits, bundles, examples, root};

const MANIFEST_SHA256: &str = "f389123234385dc2e7856f000d41a3d8307abb5a02066f6929c261d1b7aad8c6";

fn workloads() -> Vec<Workload> {
    bundles::load(
        &root().join("equality-chains/manifest.json"),
        WorkloadLimits::default(),
    )
    .unwrap()
}

#[test]
fn equality_chains_seal_twelve_mit_programs() {
    let workloads = workloads();
    assert_eq!(workloads.len(), 12);
    let record = serde_json::to_value(workloads.first().unwrap()).unwrap();
    assert_eq!(record["bundle"]["manifest"]["sha256"], MANIFEST_SHA256);
    let license = std::fs::read(root().join("equality-chains/LICENSE")).unwrap();
    let mit = std::fs::read(root().join("correctness/LICENSE")).unwrap();
    assert_eq!(license, mit);
    for workload in &workloads {
        assert!(workload.is_bundle());
        assert!(!workload.is_authored());
        assert!(!workload.is_amended());
        let contract = workload.contract().unwrap();
        assert_eq!(contract.satisfiability(), examples::Satisfiability::Sat);
        assert_eq!(contract.family(), examples::Family::All);
        assert_eq!(contract.model_count(), Some(1));
        assert_eq!(contract.cost(), None);
        assert_eq!(contract.witnesses().len(), 1);
        assert!(
            contract.witnesses()[0]
                .windows(2)
                .all(|pair| pair[0] <= pair[1])
        );
    }
}
