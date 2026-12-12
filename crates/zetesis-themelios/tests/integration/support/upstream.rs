//! The programs taken from clingo's own tests: the corpus's `curated` batch,
//! each with the complete family of its answer sets stated in its header.

use std::sync::OnceLock;
use zetesis_test_support::repository;
use zetesis_validation::examples::{self, Corpus, Limits};

/// The `curated` batch, loaded once.
fn corpus() -> &'static Corpus {
    static CORPUS: OnceLock<Corpus> = OnceLock::new();
    CORPUS.get_or_init(|| {
        examples::load(&repository::root(), "curated", Limits::default())
            .expect("the curated batch loads")
    })
}

/// A program of the batch, by its corpus id.
pub(crate) struct Program {
    case: &'static examples::Case,
}

/// Every program of the batch, in batch order.
pub(crate) fn programs() -> Vec<Program> {
    corpus()
        .cases()
        .iter()
        .map(|case| Program { case })
        .collect()
}

/// The program whose corpus id is `id`.
pub(crate) fn program(id: &str) -> Program {
    let case = corpus()
        .cases()
        .iter()
        .find(|case| case.id() == id)
        .unwrap_or_else(|| panic!("{id} is in the curated batch"));
    Program { case }
}

impl Program {
    /// The program's corpus id.
    pub(crate) fn id(&self) -> &'static str {
        self.case.id()
    }

    /// The program's text, header included.
    pub(crate) fn source(&self) -> &'static str {
        corpus()
            .files()
            .iter()
            .find(|file| file.path() == self.case.path())
            .expect("the batch read the program")
            .source()
    }

    /// Every answer set of the program, each as its sorted atoms: those its
    /// header lists, and the empty one when the header says that the answer
    /// set `@count` counts beyond them is empty, which an `@answer-set` claim
    /// cannot write.
    pub(crate) fn answer_sets(&self) -> Vec<Vec<String>> {
        let contract = self.case.contract();
        let mut sets: Vec<Vec<String>> = contract.witnesses().to_vec();
        // An unsatisfiable program's header states no count: it has none.
        let count = contract.shown_set_count().unwrap_or_else(|| {
            assert_eq!(contract.satisfiability(), examples::Satisfiability::Unsat);
            0
        });
        let listed = sets.len() as u64;
        assert!(
            count == listed || (count == listed + 1 && self.source().contains(EMPTY)),
            "{}: the header lists every answer set",
            self.case.id()
        );
        if count > listed {
            sets.push(Vec::new());
        }
        for set in &mut sets {
            set.sort();
        }
        sets
    }
}

/// The header sentence that states the unlisted answer set is empty.
const EMPTY: &str = "The remaining answer set is empty";
