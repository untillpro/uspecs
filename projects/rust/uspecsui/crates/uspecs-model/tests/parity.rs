//! The parser against `uspecs.py` of the uspecs-specshub skill: on each specification, the same number of items and of open questions,
//! and no problem where `uspecs.py` reports no error.
//!
//! `USPECS_SPECSHUB_CHECK` names `uspecs.py`, and `USPECS_SPECSHUB_SPECS` the folders of the specifications, separated by `;`; the test does nothing
//! when either is not set. It runs `uspecs.py` with `uv run`.

use std::env;
use std::process::Command;

use uspecs_model::Loader;

#[test]
fn parity_with_uspecs_py() {
    let (Ok(check), Ok(specs)) = (env::var("USPECS_SPECSHUB_CHECK"), env::var("USPECS_SPECSHUB_SPECS")) else {
        eprintln!("parity skipped: set USPECS_SPECSHUB_CHECK and USPECS_SPECSHUB_SPECS");
        return;
    };
    for spec in specs.split(';').filter(|spec| !spec.is_empty()) {
        let output = Command::new("uv")
            .args(["run", &check, spec])
            .env("PYTHONUTF8", "1")
            .env("PYTHONIOENCODING", "utf-8")
            .output()
            .expect("uv runs uspecs.py");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let summary = stdout.lines().rev().find(|line| line.ends_with(" errors")).unwrap_or_else(|| panic!("{spec}: no summary from uspecs.py:\n{stdout}"));
        let numbers: Vec<usize> = summary.split_whitespace().filter_map(|word| word.parse().ok()).collect();
        let (items, errors) = (numbers[0], numbers[1]);
        // The open questions, a line each of an item or of a term of the glossary that holds some, `todo: <file>:<line>: <holder>: 2 open
        // question(s)`, since 0.35, or `todo: <file>:<line>: <holder>: 2 // TODO` before
        let todos: usize = stdout
            .lines()
            .filter(|line| line.starts_with("todo: ") && !line.contains(": uspecs-specshub/"))
            .filter_map(|line| line.strip_suffix(" open question(s)").or_else(|| line.strip_suffix(" // TODO"))?.rsplit_once(' ')?.1.parse::<usize>().ok())
            .sum();

        let model = Loader::new(spec).load();
        assert_eq!(model.items.len(), items, "{spec}: the items, as uspecs.py counts them");
        assert_eq!(model.open_questions(), todos, "{spec}: the open questions, as uspecs.py counts them");
        if errors == 0 {
            let problems: Vec<String> = model.problems.iter().map(|p| format!("{}:{}: {}: {}", p.file, p.line, p.rule, p.message)).collect();
            assert!(problems.is_empty(), "{spec}: uspecs.py reports no error, the parser reports:\n{}", problems.join("\n"));
        }
        eprintln!("{spec}: {items} items, {todos} open questions, {} links, {} problems, as uspecs.py", model.links.len(), model.problems.len());
    }
}
