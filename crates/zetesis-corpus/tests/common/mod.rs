//! A repository for the runner's tests.

/// A repository whose corpus registers each `(name, text)` as an authored
/// standalone program and lists them all, in order, in the batch `b` and in
/// the batch `comprehensive`, which `check` requires to list every live id.
pub(crate) fn repository_of(programs: &[(&str, &str)]) -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let corpus = directory.path().join("corpus");
    std::fs::create_dir_all(corpus.join("standalone/t")).unwrap();
    std::fs::create_dir_all(corpus.join("batches")).unwrap();
    let mut entries = Vec::new();
    for (name, text) in programs {
        let program = format!("corpus/standalone/t/{name}.lp");
        std::fs::write(directory.path().join(&program), text).unwrap();
        entries.push(serde_json::json!({
            "id": format!("t/{name}"), "program": program,
            "origin": {"kind": "authored"}, "aliases": []
        }));
    }
    let index = serde_json::json!({
        "schema_version": 5, "entries": entries, "included": [], "retired": []
    });
    std::fs::write(corpus.join("index.json"), index.to_string()).unwrap();
    let ids: Vec<String> = programs
        .iter()
        .map(|(name, _)| format!("t/{name}"))
        .collect();
    let batch = serde_json::json!({
        "schema_version": 2, "description": "a test batch",
        "profile": {"deadline_seconds": 60, "answer_bytes": 1_048_576},
        "ids": ids
    });
    for name in ["b", "comprehensive"] {
        let path = corpus.join(format!("batches/{name}.json"));
        std::fs::write(path, batch.to_string()).unwrap();
    }
    directory
}
