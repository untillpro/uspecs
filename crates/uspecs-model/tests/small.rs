//! The parser on a small specification written by the test: its items, links both ways, states, problems, and a reload that reads
//! only the file that changed.

use std::fs;
use std::path::{Path, PathBuf};

use uspecs_model::{Kind, Loader};

const FILES: [(&str, &str); 12] = [
    (
        "README.md",
        "---\nspecshub: 0.6\n---\n\n# Shop\n\nA small shop.\n\n- status: proposed\n\n## Contents\n\n- [Goals](goals/README.md): goals\n- [Contexts](contexts/README.md): contexts\n",
    ),
    ("goals/README.md", "# Goals\n\nWhat the shop is for.\n"),
    ("goals/G-1.md", "# G-1: Sell online\n\nCustomers buy online.\n\n- status: proposed\n"),
    ("normative/README.md", "# Normative\n\nThe rules of the shop.\n"),
    (
        "normative/AR-1.md",
        "# AR-1: Staff and refunds\n\nWhat staff may not do with orders.\n\n- status: proposed\n\n## Restrictions\n\n### AR-1-1: No refund\n\nStaff refunds no order.\n\n- status: proposed\n- entities: [`Order`]\n- operations: delete\n",
    ),
    ("contexts/README.md", "# Contexts\n\nThe areas of the shop.\n\n- [`shop`] Selling\n\n[`shop`]: shop/README.md\n"),
    ("contexts/shop/README.md", "# shop\n\nSelling.\n\n- status: proposed\n"),
    ("contexts/shop/model/README.md", "# Model\n\nThe terms of selling.\n"),
    (
        "contexts/shop/model/Order.md",
        "# Order\n\nWhat a customer buys.\n\n- status: proposed\n- type: Entity\n- states:\n  - Open -> Paid: the customer pays\n\n## Rules\n\n### Order-BR-1: Never empty\n\nAn order has a line.\n\n- status: proposed\n",
    ),
    ("contexts/shop/uc/README.md", "# Use cases\n\nThe use cases of selling.\n"),
    (
        "contexts/shop/uc/UC-1.md",
        "# UC-1: Pay an order\n\n- upstreams: [G-1]\n- status: proposed\n- precondition: The [`Order`] is `Open`\n\n## main\n\n1. System takes the payment ([G-1])\n2. System closes the [`Order`]\n   - outcomes: [`Order`].total `Paid`\n\n- ending: success\n\n## 1a. Payment fails ([G-9])\n\n1. System shows why\n\n- ending: fail\n",
    ),
    (
        "contexts/shop/uc/UC-2.md",
        "# UC-2: Refund an order\n\n- status: proposed\n\n## main\n\n1. [UC-1] Pay an order\n2. System deletes the [`Order`]\n   - outcomes: deleted [`Order`]\n\n- ending: success\n",
    ),
];

fn write_spec(root: &Path) {
    for (path, text) in FILES {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("folder created");
        fs::write(file, text).expect("file written");
    }
}

fn spec_folder() -> PathBuf {
    let root = std::env::temp_dir().join(format!("uspecs-model-small-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    root
}

#[test]
fn small_specification() {
    let root = spec_folder();
    write_spec(&root);
    let mut loader = Loader::new(&root);
    let model = loader.load();

    let ids: Vec<&str> = model.items.iter().map(|item| item.qid.as_str()).collect();
    assert_eq!(
        ids,
        ["G-1", "AR-1", "AR-1-1", "shop", "Order", "Order-BR-1", "UC-1", "UC-1-main", "UC-1-1", "UC-1-2", "UC-1-1a", "UC-1-1a1", "UC-2", "UC-2-main", "UC-2-1", "UC-2-2"]
    );
    assert_eq!(model.product.as_ref().map(|product| product.title.as_str()), Some("Shop"));
    assert_eq!(model.product.as_ref().and_then(|product| product.specshub.as_deref()), Some("0.6"));

    let item = |qid: &str| model.by_qid[qid];
    // The line of an AccessRule is a part of it, as a step is of its use case
    assert_eq!(model.items[item("AR-1-1")].kind, Kind::AccessLine);
    assert_eq!(model.top(item("AR-1-1")), item("AR-1"));
    // An outcome with the field it writes, and one that deletes its Entity
    let paid = &model.items[item("UC-1-2")].outcomes[0];
    assert_eq!((paid.fields.as_slice(), paid.change.as_deref(), paid.state.as_deref()), (&["total".to_string()][..], None, Some("Paid")));
    assert_eq!(model.items[item("UC-2-2")].outcomes[0].change.as_deref(), Some("deleted"));
    assert_eq!(model.items[item("Order")].context, Some(item("shop")));
    assert_eq!(model.items[item("UC-1-2")].context, Some(item("shop")));
    assert_eq!(model.top(item("UC-1-1a1")), item("UC-1"));
    assert_eq!(model.items[item("UC-2-1")].kind, Kind::ReferenceStep);

    // G-1 is the upstream of the use case, and of its first step
    let linked_by: Vec<(&str, bool)> = model.links_in[item("G-1")].iter().map(|&link| (model.items[model.links[link].from].qid.as_str(), model.links[link].upstream)).collect();
    assert_eq!(linked_by, [("UC-1", true), ("UC-1-1", true)]);
    assert!(model.links_in[item("UC-1")].iter().any(|&link| model.items[model.links[link].from].qid == "UC-2-1"));

    let states = &model.states[&item("Order")];
    let open = states.iter().find(|row| row.state == "Open").expect("Open");
    let paid = states.iter().find(|row| row.state == "Paid").expect("Paid");
    assert_eq!(open.needed_by, [item("UC-1")]);
    assert_eq!(paid.set_by, [item("UC-1")]);

    let problems: Vec<(&str, usize, &str)> = model.problems.iter().map(|p| (p.file.as_str(), p.line, p.rule.as_str())).collect();
    assert_eq!(problems, [("contexts/shop/uc/UC-1.md", 15, "BR-9")]);
    assert_eq!(model.problems_of(item("UC-1-1a")).count(), 1);

    let goals = &model.indexes[model.index_by_path["goals"]];
    assert_eq!(goals.title, "Goals");
    assert_eq!(goals.text, ["What the shop is for."]);
    assert_eq!(model.collection_of(item("UC-1")), "contexts/shop/uc");
    assert_eq!(model.collection_of(item("shop")), "contexts/shop");
    assert!(model.index_by_path.contains_key("contexts/shop/model"));

    assert_eq!(model.stats.parsed, model.stats.files);
    assert_eq!(loader.load().stats.parsed, 0);
    fs::write(root.join("goals/G-1.md"), "# G-1: Sell on the web\n\nCustomers buy on the web.\n\n- status: approved\n").expect("file written");
    let model = loader.load();
    assert_eq!(model.stats.parsed, 1);
    assert_eq!(model.items[model.by_qid["G-1"]].status(), Some("approved"));

    let _ = fs::remove_dir_all(&root);
}
