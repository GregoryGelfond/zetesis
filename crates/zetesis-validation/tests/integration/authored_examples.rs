//! Fixture integrity is portable; complete clingo contract checks are opt-in.
mod algebraic_classes;
mod shifted_sum;
mod strategic_companies;
mod two_qbf;
mod two_qbf_cores;
use std::collections::BTreeSet;
use zetesis_test_support::repository::root;
use zetesis_validation::{
    examples,
    performance::{
        bundles,
        matrix::{Workload, WorkloadLimits},
        scalability,
    },
};

fn defaults() -> Vec<Workload> {
    let mut workloads = scalability::defaults(&root(), WorkloadLimits::default()).unwrap();
    workloads.push(scalability::sudoku(&root(), WorkloadLimits::default()).unwrap());
    workloads.push(scalability::einstein(&root(), WorkloadLimits::default()).unwrap());
    workloads
}

#[test]
fn reviewed_default_sources_retain_their_shared_typed_contracts() {
    let workloads = defaults();
    assert_eq!(
        workloads.iter().map(Workload::entry).collect::<Vec<_>>(),
        [
            "corpus/standalone/n-queens/variant-07.lp",
            "corpus/standalone/pigeonhole/variant-01.lp",
            "corpus/standalone/mastermind/variant-01.lp",
            "corpus/standalone/mastermind/variant-02.lp",
            "corpus/standalone/prime-sieve/variant-01.lp",
            "corpus/standalone/subset-sum/variant-01.lp",
            "corpus/standalone/sudoku/variant-01.lp",
            "corpus/standalone/einstein-riddle/variant-01.lp"
        ]
    );
    for (workload, count) in workloads.iter().zip([92, 0, 6_080, 1, 1, 15, 1, 1]) {
        assert!(workload.is_authored());
        assert!(!workload.is_amended());
        assert!(!workload.is_generated());
        let contract = workload.contract().unwrap();
        assert_eq!(contract.model_count(), Some(count));
        assert_eq!(contract.family(), examples::Family::All);
        assert_eq!(
            contract.satisfiability(),
            if count == 0 {
                examples::Satisfiability::Unsat
            } else {
                examples::Satisfiability::Sat
            }
        );
        let value = serde_json::to_value(workload).unwrap();
        assert!(value.get("manifest_sha256").is_none());
        assert!(value.get("authored").is_some());
        assert_eq!(
            value["sources"][0]["base_sha256"],
            value["sources"][0]["derived_sha256"]
        );
    }
    assert_eq!(workloads[3].contract().unwrap().witnesses()[0].len(), 6);
    assert_eq!(workloads[6].contract().unwrap().witnesses()[0].len(), 81);
    assert_eq!(workloads[7].contract().unwrap().witnesses()[0].len(), 5);
}

#[test]
fn scaling_population_has_distinct_sizes_and_reference_qualified_amendments() {
    let corpus =
        examples::load(&root(), examples::CORRECTNESS, examples::Limits::default()).unwrap();
    let workloads =
        scalability::workloads(&corpus, &root(), true, WorkloadLimits::default()).unwrap();
    assert_eq!(workloads.len(), 21);
    assert_eq!(
        workloads
            .iter()
            .map(Workload::identity)
            .collect::<BTreeSet<_>>()
            .len(),
        21
    );
    assert_eq!(
        workloads
            .iter()
            .filter(|workload| workload.is_authored())
            .count(),
        18
    );
    assert_eq!(
        workloads
            .iter()
            .filter(|workload| workload.is_amended())
            .count(),
        10
    );
    assert_eq!(
        workloads[9].entry(),
        "corpus/standalone/mastermind/variant-02.lp"
    );
    assert_eq!(
        workloads[13].entry(),
        "corpus/standalone/sudoku/variant-01.lp"
    );
    assert_eq!(
        workloads[20].entry(),
        "corpus/standalone/einstein-riddle/variant-01.lp"
    );
    for workload in &workloads {
        assert_eq!(workload.contract().is_none(), workload.is_amended());
    }
    let edits: Vec<_> = workloads[..9]
        .iter()
        .map(|workload| {
            let value = serde_json::to_value(workload).unwrap();
            value["sources"][0]["edits"].clone()
        })
        .collect();
    assert_eq!(edits[0], serde_json::json!([]));
    assert_eq!(edits[5], serde_json::json!([]));
    assert_eq!(edits[1][0]["before"], "8");
    assert_eq!(edits[1][0]["after"], "9");
    assert_eq!(edits[2][0]["after"], "10");
    assert_eq!(edits[3][0]["before"], "7");
    assert_eq!(edits[3][0]["after"], "5");
    assert_eq!(edits[4][0]["after"], "6");
    assert_eq!(edits[6][0]["before"], "6");
    assert_eq!(edits[6][0]["after"], "5");
    assert_eq!(edits[7], serde_json::json!([]));
    assert_eq!(edits[8][0]["before"], "6");
    assert_eq!(edits[8][0]["after"], "8");
}

#[test]
fn arithmetic_sizes_follow_the_established_population() {
    let corpus =
        examples::load(&root(), examples::CORRECTNESS, examples::Limits::default()).unwrap();
    let workloads =
        scalability::workloads(&corpus, &root(), false, WorkloadLimits::default()).unwrap();
    assert_eq!(workloads.len(), 20);
    assert_eq!(
        workloads[..14]
            .iter()
            .map(Workload::entry)
            .collect::<Vec<_>>(),
        [
            "corpus/standalone/n-queens/variant-07.lp",
            "corpus/standalone/n-queens/variant-07.lp",
            "corpus/standalone/n-queens/variant-07.lp",
            "corpus/standalone/pigeonhole/variant-01.lp",
            "corpus/standalone/pigeonhole/variant-01.lp",
            "corpus/standalone/pigeonhole/variant-01.lp",
            "corpus/standalone/mastermind/variant-01.lp",
            "corpus/standalone/mastermind/variant-01.lp",
            "corpus/standalone/mastermind/variant-01.lp",
            "corpus/standalone/mastermind/variant-02.lp",
            "corpus/standalone/n-queens/variant-02.lp",
            "corpus/standalone/send-money/variant-01.lp",
            "corpus/instances/task-allocation/variant-04/05-larger-mix.lp",
            "corpus/standalone/sudoku/variant-01.lp",
        ]
    );
    for (workload, entry, before, after) in [
        (&workloads[14], "prime-sieve", "30", None),
        (&workloads[15], "prime-sieve", "30", Some("100")),
        (&workloads[16], "prime-sieve", "30", Some("300")),
        (&workloads[17], "subset-sum", "12", None),
        (&workloads[18], "subset-sum", "12", Some("20")),
        (&workloads[19], "subset-sum", "12", Some("30")),
    ] {
        assert_eq!(
            workload.entry(),
            format!("corpus/standalone/{entry}/variant-01.lp")
        );
        let value = serde_json::to_value(workload).unwrap();
        let source = &value["sources"][0];
        let edits = source["edits"].as_array().unwrap();
        if let Some(after) = after {
            assert_eq!(edits.len(), 1);
            assert_eq!(edits[0]["before"], before);
            assert_eq!(edits[0]["after"], after);
            assert_ne!(source["base_sha256"], source["derived_sha256"]);
            assert!(workload.contract().is_none());
        } else {
            assert_eq!(edits.as_slice(), [] as [serde_json::Value; 0]);
            assert_eq!(source["base_sha256"], source["derived_sha256"]);
            assert!(workload.contract().is_some());
        }
    }
}

#[test]
fn prime_default_contract_lists_exactly_the_primes() {
    let workloads = defaults();
    let contract = workloads[4].contract().unwrap();
    let mut primes = (2_u32..=30)
        .filter(|number| (2..*number).all(|divisor| number % divisor != 0))
        .map(|number| format!("prime({number})"))
        .collect::<Vec<_>>();
    primes.sort();
    assert_eq!(primes.len(), 10);
    assert_eq!(contract.witnesses(), [primes]);
    assert_eq!(contract.model_count(), Some(1));
}

#[test]
fn subset_default_contract_lists_every_distinct_weight_solution() {
    let workloads = defaults();
    let contract = workloads[5].contract().unwrap();
    let expected = (0_u32..(1 << 12))
        .map(|mask| {
            (1_u32..=12)
                .filter(|item| mask & (1 << (item - 1)) != 0)
                .collect::<Vec<_>>()
        })
        .filter(|items| items.iter().sum::<u32>() == 12)
        .map(|items| {
            items
                .iter()
                .map(|item| format!("selected({item})"))
                .collect::<BTreeSet<_>>()
        })
        .collect::<BTreeSet<_>>();
    let recorded = contract
        .witnesses()
        .iter()
        .map(|witness| witness.iter().cloned().collect::<BTreeSet<_>>())
        .collect::<BTreeSet<_>>();
    assert_eq!(expected.len(), 15);
    assert_eq!(recorded, expected);
    assert_eq!(contract.witnesses().len(), 15);
    assert_eq!(contract.model_count(), Some(15));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
#[ignore = "requires clingo: default authored families satisfy their contracts"]
fn default_authored_families_satisfy_their_contracts() {
    use std::time::Duration;
    use zetesis_clingo_support as oracle;
    for workload in defaults() {
        let run = oracle::run_in(
            &root(),
            ["--models=0", "--outf=2", workload.entry()],
            &oracle::DECIDED,
            oracle::Limits {
                timeout: Duration::from_mins(1),
                max_output_bytes: 8 * 1024 * 1024,
            },
        );
        let answers = oracle::answers(&run);
        workload.contract().unwrap().check(&answers).unwrap();
        println!(
            "pass: {} complete_models={}",
            workload.entry(),
            answers.model_count()
        );
    }
}

#[test]
fn maintained_corpus_appends_the_vaelii_bundles_to_the_batch() {
    let catalog =
        examples::load(&root(), examples::CORRECTNESS, examples::Limits::default()).unwrap();
    // The campaign's corpus default admits the reconstructed bundle's sources.
    let workloads = zetesis_validation::performance::corpus::workloads(
        &catalog,
        &root(),
        WorkloadLimits {
            total_source_bytes: 8_388_608,
            ..WorkloadLimits::default()
        },
    )
    .unwrap();
    assert_eq!(catalog.cases().len(), 94);
    assert_eq!(workloads.len(), 115);
    for (workload, case) in workloads[..94].iter().zip(catalog.cases()) {
        assert_eq!(workload.entry(), case.path());
        assert_eq!(workload.contract(), Some(case.contract()));
        assert_eq!(
            serde_json::to_value(workload).unwrap()["batch_sha256"],
            catalog.batch_sha256()
        );
    }
    assert_eq!(
        workloads[94].entry(),
        "corpus/instances/labelled-edge-join/variant-01/01-random-dag-1k.lp"
    );
    assert_eq!(
        workloads[105].entry(),
        "corpus/instances/stratified-reachability/variant-01/02-random-dag-10k.lp"
    );
    assert_eq!(
        workloads[106].entry(),
        "corpus/standalone/facts/single-fact.lp"
    );
    assert_eq!(
        workloads[114].entry(),
        "corpus/standalone/vertex-cover/ground-60.lp"
    );
    assert!(workloads[94..].iter().all(Workload::is_bundle));
    assert_eq!(
        workloads
            .iter()
            .map(Workload::identity)
            .collect::<BTreeSet<_>>()
            .len(),
        115
    );
}
