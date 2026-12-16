//! A repository, fake systems and a run file for the tests of `measure`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use zetesis_bench::config::Configuration;
use zetesis_bench::host::Host;
use zetesis_bench::measure::{self, Environment};
use zetesis_bench::report::{Report, Tool, Verdict};
use zetesis_test_support::scripts;

use crate::support::seals::file_seal;

/// The shared file the program `t/b` includes.
pub(crate) const SHARED: &str = "corpus/shared/t/facts.lp";

/// A temporary repository whose corpus holds the authored programs `t/a`
/// and `t/b`, the second including [`SHARED`], both in the batch `b`, with
/// a profile of `deadline_seconds` and `answer_bytes`; and a directory of
/// fake systems.
pub(crate) struct Repository {
    directory: tempfile::TempDir,
}

impl Repository {
    pub(crate) fn new(deadline_seconds: u64, answer_bytes: u64) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        for folder in [
            "corpus/standalone/t",
            "corpus/shared/t",
            "corpus/batches",
            "bin",
        ] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::write(root.join("corpus/standalone/t/a.lp"), "a.\n").unwrap();
        std::fs::write(
            root.join("corpus/standalone/t/b.lp"),
            "#include \"../../shared/t/facts.lp\".\nb :- f.\n",
        )
        .unwrap();
        std::fs::write(root.join(SHARED), "f.\n").unwrap();
        let entry = |id: &str| {
            serde_json::json!({
                "id": format!("t/{id}"), "program": format!("corpus/standalone/t/{id}.lp"),
                "origin": {"kind": "authored"}, "aliases": []
            })
        };
        let index = serde_json::json!({
            "schema_version": 5, "entries": [entry("a"), entry("b")],
            "included": [{"path": SHARED, "origin": {"kind": "authored"}}], "retired": []
        });
        std::fs::write(root.join("corpus/index.json"), index.to_string()).unwrap();
        let batch = serde_json::json!({
            "schema_version": 2, "description": "a test batch",
            "profile": {"deadline_seconds": deadline_seconds, "answer_bytes": answer_bytes},
            "ids": ["t/a", "t/b"]
        });
        std::fs::write(root.join("corpus/batches/b.json"), batch.to_string()).unwrap();
        Self { directory }
    }

    /// A repository of a 60-second deadline and a 1 MiB answer allowance,
    /// limits no test reaches unless it means to.
    pub(crate) fn standard() -> Self {
        Self::new(60, 1 << 20)
    }

    /// [`Repository::standard`], its batch `b` cut to the one case `t/a`.
    pub(crate) fn one_case() -> Self {
        let repository = Self::standard();
        let path = repository.root().join("corpus/batches/b.json");
        let mut batch: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        batch["ids"] = serde_json::json!(["t/a"]);
        std::fs::write(&path, batch.to_string()).unwrap();
        repository
    }

    pub(crate) fn root(&self) -> &Path {
        self.directory.path()
    }

    /// A fake system named `name`: a shell script of `body`, in `bin/`.
    pub(crate) fn system(&self, name: &str, body: &str) -> PathBuf {
        let path = self.root().join("bin").join(name);
        scripts::executable(&path, body);
        path
    }

    /// A script body that appends a line to `log`: the system's name and
    /// its first argument, so that a test reads the order of the processes.
    pub(crate) fn logging(&self, name: &str, then: &str) -> String {
        let log = scripts::quote(&self.root().join("log"));
        format!("echo \"{name} $1\" >> {log}\n{then}")
    }

    pub(crate) fn log(&self) -> Vec<String> {
        std::fs::read_to_string(self.root().join("log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    pub(crate) fn environment(&self) -> Environment {
        Environment {
            root: self.root().to_owned(),
            search_path: Some(self.root().join("bin").into_os_string()),
            tool: Tool {
                name: "zetesis-bench".into(),
                version: "0.0.0".into(),
                executable: file_seal(),
            },
            host: Host::default(),
        }
    }

    pub(crate) fn measure(&self, run_file: &str) -> Result<Report, measure::Error> {
        self.measure_with(run_file, &AtomicBool::new(false))
    }

    /// The report of one round of the one system `name`, read by `reads`.
    pub(crate) fn run_once(&self, name: &str, reads: &str) -> Report {
        self.measure(&run_file("rounds = 1", &[(name, reads)]))
            .unwrap()
    }

    pub(crate) fn measure_with(
        &self,
        run_file: &str,
        cancelled: &AtomicBool,
    ) -> Result<Report, measure::Error> {
        let configuration = Configuration::parse(run_file.as_bytes()).unwrap();
        measure::measure(&configuration, self.environment(), cancelled)
    }
}

/// The text of a fixture of `tests/fixtures/bench`, as a shell command
/// that prints it.
pub(crate) fn print_fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/bench")
        .join(name);
    format!("cat {}", scripts::quote(&path))
}

/// Seconds a fake system of [`escaping`] lives when no test should outlast
/// it.
pub(crate) const OUTLIVES_THE_TEST: &str = "30";

/// End the process `child` that a run gave up.
pub(crate) fn kill(child: u32) {
    let killed = std::process::Command::new("kill")
        .args(["-KILL", &child.to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
}

/// The body of a fake system that leaves its process group for its
/// parent's, so that a signal to its own group misses it, then lives
/// `seconds` and exits with status 0.
pub(crate) fn escaping(seconds: &str) -> String {
    format!(
        "exec perl -e 'setpgrp(0, getpgrp(getppid())) or die \"setpgrp: $!\"; \
         select(undef, undef, undef, {seconds}); exit 0'"
    )
}

/// The two-answer zetesis fixture, whose statistics name `executable`, as
/// a shell command that prints it.
pub(crate) fn naming(repository: &Repository, executable: &serde_json::Value) -> String {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bench/zetesis-two-answers.json");
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture).unwrap()).unwrap();
    document["statistics"] = serde_json::json!({ "executable": executable });
    let path = repository.root().join("document.json");
    std::fs::write(&path, document.to_string()).unwrap();
    format!("cat {}", scripts::quote(&path))
}

/// A run file of one round of the system `zetesis`, whose document names
/// as the executable that solved one that does not exist.
pub(crate) fn naming_an_absent_executable(repository: &Repository) -> String {
    let absent = repository.root().join("absent");
    let named = serde_json::json!(absent.to_str().unwrap());
    let body = format!("{}\nexit 0", naming(repository, &named));
    repository.system("zetesis", &body);
    run_file("rounds = 1", &[("zetesis", "zetesis-json")])
}

/// A run file of one round over the batch `b` and `systems`, each
/// `(name, reads)`, whose command is `name {program}`.
pub(crate) fn run_file(head: &str, systems: &[(&str, &str)]) -> String {
    let mut text = format!("batch = \"b\"\n{head}\n");
    for (name, reads) in systems {
        let _ = write!(
            text,
            "[[system]]\nname = \"{name}\"\ncommand = [\"{name}\", \"{{program}}\"]\n\
             reads = \"{reads}\"\n"
        );
    }
    text
}

/// The body of a fake system that changes its own executable as it runs.
pub(crate) const CHANGES_ITSELF: &str = "echo '# ran' >> \"$0\"";

/// A run file of one round over the batch `b` and a system `s` that cannot
/// start: its command names, by its path, a file that may not be executed.
pub(crate) fn unstartable(repository: &Repository) -> String {
    use std::os::unix::fs::PermissionsExt as _;
    let path = repository.system("s", "exit 0");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    format!(
        "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
         command = ['{}', \"{{program}}\"]\nreads = \"none\"\n",
        path.display()
    )
}

/// A run file of one round over the batch `b` and the one system `s`,
/// whose version command is `s --version` and must report `expected`.
pub(crate) fn versioned(expected: &str) -> String {
    format!(
        "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
         command = [\"s\", \"{{program}}\"]\nreads = \"none\"\n\
         expect_version = \"{expected}\"\n"
    )
}

/// A system `s` that gives its start signal by creating the returned
/// file, when `stage` is `run` or when it is asked its version (`version`),
/// then waits longer than any test.
pub(crate) fn signalling(repository: &Repository, stage: Stage) -> PathBuf {
    let started = repository.root().join("started");
    let touch = format!("touch {}; exec sleep 30", scripts::quote(&started));
    let body = match stage {
        Stage::Run => touch,
        Stage::Version => format!("if [ \"$1\" = --version ]; then {touch}; fi"),
    };
    repository.system("s", &body);
    started
}

/// Where a fake system of [`signalling`] gives its start signal.
#[derive(Clone, Copy)]
pub(crate) enum Stage {
    /// When it is run on a case.
    Run,
    /// When its version command runs.
    Version,
}

/// Whether `path` exists within `within`, looked for every 10 ms: the start
/// signal a fake system gives by creating it.
pub(crate) fn appears(path: &Path, within: Duration) -> bool {
    let deadline = Instant::now() + within;
    while !path.exists() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// The verdicts of a report, in the order run.
pub(crate) fn verdicts(report: &Report) -> Vec<&Verdict> {
    report
        .observations()
        .iter()
        .map(|observation| &observation.verdict)
        .collect()
}

/// The report of one round of a system `name` of `body`, read by `reads`,
/// in a [`Repository::standard`].
pub(crate) fn one_round(name: &str, body: &str, reads: &str) -> Report {
    let repository = Repository::standard();
    repository.system(name, body);
    repository.run_once(name, reads)
}
