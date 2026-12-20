//! How far an item is, on a small specification written by the test: what an item that no Scenario verifies writes itself,
//! `- progress:`, a use case with no Scenario too, which counts in its goal and in a Journey through it; and what its Scenarios say,
//! whatever a use case with one writes.

use std::fs;
use std::path::PathBuf;

use uspecs_model::{Loader, Model, Progress};

const FILES: [(&str, &str); 21] = [
    ("_index.md", "---\nspecshub: 0.34\n---\n\n# Shop\n\nA small shop.\n\n- status: approved\n"),
    ("goals/_index.md", "# Goals\n\nWhat the shop is for.\n"),
    ("goals/G-1.md", "# G-1: Sell online\n\nCustomers buy online.\n\n- status: approved\n"),
    ("goals/G-2.md", "# G-2: Ship in a day\n\nAn order leaves the day it is paid.\n\n- status: approved\n"),
    ("normative/_index.md", "# Rules and requirements\n\nThe rules of the shop.\n"),
    ("normative/R-1.md", "# R-1: No card data\n\nThe shop keeps no card data.\n\n- upstreams: [G-1]\n- status: approved\n- progress: verified\n"),
    ("normative/R-2.md", "# R-2: Pages in a second\n\nA page shows in a second.\n\n- upstreams: [G-1]\n- status: approved\n- progress: implemented\n"),
    ("normative/R-3.md", "# R-3: Two languages\n\nThe shop speaks two languages.\n\n- upstreams: [G-1]\n- status: approved\n"),
    ("normative/R-4.md", "# R-4: A third language\n\nThe shop speaks a third language.\n\n- upstreams: [G-1]\n- status: deferred\n- progress: verified\n"),
    ("normative/R-5.md", "# R-5: A dark theme\n\nThe shop has a dark theme.\n\n- upstreams: [G-1]\n- status: approved\n- progress: partly\n"),
    ("contexts/_index.md", "# Contexts\n\nThe areas of the shop.\n"),
    ("contexts/shop/_index.md", "# shop\n\nSelling.\n\n- status: approved\n"),
    ("contexts/shop/uc/_index.md", "# Use cases\n\nThe use cases of selling.\n"),
    // No Scenario, and it writes how far the whole of it is; its requirement writes its own, and is as far
    (
        "contexts/shop/uc/UC-1.md",
        "# UC-1: Pay an order\n\n- upstreams: [G-1]\n- status: approved\n- progress: verified\n\n## main\n\n1. System takes the payment\n\n- ending: success\n\n\
         ## Requirements\n\n### UC-1-R1: A receipt\n\nThe customer gets a receipt.\n\n- status: approved\n- progress: verified\n",
    ),
    // A Scenario names its main path, so what it writes is not read
    ("contexts/shop/uc/UC-2.md", "# UC-2: Refund an order\n\n- upstreams: [G-1]\n- status: approved\n- progress: verified\n\n## main\n\n1. System pays the customer back\n\n- ending: success\n"),
    ("contexts/shop/uc/UC-3.md", "# UC-3: Ship an order\n\n- upstreams: [G-2]\n- status: approved\n- progress: implemented\n\n## main\n\n1. System prints the label\n\n- ending: success\n"),
    // No Scenario, and it writes nothing: nobody has said how far it is
    ("contexts/shop/uc/UC-4.md", "# UC-4: Cancel an order\n\n- upstreams: [G-1]\n- status: approved\n\n## main\n\n1. System cancels the order\n\n- ending: success\n"),
    ("contexts/shop/verification/_index.md", "# Verification\n\nThe Scenarios of selling.\n"),
    ("contexts/shop/verification/UC-2.feature", "Feature: Refund an order\n\n  @SC-1 @approved @UC-2-main\n  Scenario: The customer is paid back\n    Given a paid order\n    Then it is refunded\n"),
    ("journeys/_index.md", "# Journeys\n\nThe journeys of the shop.\n"),
    // A Journey through a use case written verified and one written implemented
    (
        "journeys/UC-5.md",
        "# UC-5: Buy and receive\n\n- upstreams: [G-1]\n- status: approved\n\n## main\n\n1. [UC-1] Pay an order\n2. [UC-3] Ship an order\n\n- ending: success\n",
    ),
];

fn load() -> Model {
    let root: PathBuf = std::env::temp_dir().join(format!("uspecs-model-progress-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in FILES {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("folder created");
        fs::write(file, text).expect("file written");
    }
    let model = Loader::new(&root).load();
    let _ = fs::remove_dir_all(&root);
    model
}

#[test]
fn written_progress() {
    let model = load();
    let problems: Vec<String> = model.problems.iter().map(|p| format!("{}:{}: {}: {}", p.file, p.line, p.rule, p.message)).collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let item = |qid: &str| model.by_qid[qid];
    let progress = |qid: &str| model.progress_of(item(qid));
    let writes = |qid: &str| model.writes_progress(item(qid));

    // A requirement is as far as it writes; none when it writes nothing, or a word that is not written, and for a deferred one
    assert_eq!(["R-1", "R-2", "R-3", "R-4", "R-5"].map(progress), [Some(Progress::Verified), Some(Progress::Implemented), None, None, None]);
    assert_eq!(["R-1", "R-2", "R-3", "R-4", "R-5"].map(writes), [true, true, false, false, false]);
    // A part of a use case, its requirement, writes its own
    assert_eq!((progress("UC-1-R1"), writes("UC-1-R1")), (Some(Progress::Verified), true));

    // A use case with no Scenario is as far as it writes, for the whole of it, with no Scenario counted
    assert_eq!((progress("UC-1"), writes("UC-1")), (Some(Progress::Verified), true));
    assert_eq!((progress("UC-3"), writes("UC-3")), (Some(Progress::Implemented), true));
    let paid = &model.use_cases[&item("UC-1")];
    assert_eq!((paid.done, paid.verified, paid.total, paid.bare_paths()), (0, 0, 0, 1));
    // One that a Scenario names is as far as its Scenarios say, whatever it writes
    assert_eq!((progress("UC-2"), writes("UC-2")), (Some(Progress::Open), false));
    // One with neither has no Scenarios, and nobody has said how far it is
    assert_eq!((progress("UC-4"), writes("UC-4")), (Some(Progress::Unknown), false));
    // A Scenario says it by its flag, and never writes it
    assert_eq!((progress("SC-1"), writes("SC-1")), (Some(Progress::Open), false));

    // A use case that writes how far it is counts in its goal: G-2 of UC-3 alone; G-1 of UC-1, verified, UC-2, open, and UC-4, unknown,
    // its Journey not counted
    let shipped = &model.goals[&item("G-2")];
    assert_eq!((shipped.progress, shipped.done, shipped.use_cases.as_slice()), (Progress::Implemented, 1, &[item("UC-3")][..]));
    let sold = &model.goals[&item("G-1")];
    assert_eq!((sold.progress, sold.done, sold.use_cases.len(), sold.aside.as_slice()), (Progress::Partly, 1, 3, &[item("UC-5")][..]));
    assert!(!writes("G-1"));

    // And in a Journey through it: one verified and one implemented make it implemented
    let journey = &model.use_cases[&item("UC-5")];
    assert_eq!((journey.progress, journey.done, journey.verified, journey.total), (Progress::Implemented, 2, 1, 2));
    assert_eq!(journey.through, [item("UC-1"), item("UC-3")]);
    assert!(!writes("UC-5"));
}
