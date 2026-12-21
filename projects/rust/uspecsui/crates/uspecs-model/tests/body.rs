//! The body of an item on a small specification written by the test: the lines after its fields, up to the next item or `##` of its file,
//! without its link definitions, as blocks; in a file of its own, in a rule of an element, in a UCRequirement, in a use case before its
//! paths, and the rows of a Lookup; its open questions, alerts at the top level, are blocks of their own, and they and its `// TODO` marks of
//! before 0.35 are open questions of the item, but its decisions, as `uspecs.py` counts them.

use std::fs;
use std::path::PathBuf;

use uspecs_model::{Block, ListItem, Loader, Severity};

const FILES: [(&str, &str); 13] = [
    ("README.md", "---\nspecshub: 0.17\n---\n\n# Shop\n\nA small shop.\n\n- status: proposed\n"),
    ("normative/README.md", "# Rules and requirements\n\nThe rules of the shop.\n"),
    (
        "normative/BR-1.md",
        "# BR-1: Orders by channel\n\nAn order takes the type of its channel.\n\n- status: proposed\n\n| Channel | [`Order`] |\n| ------- | --------- |\n| web     | `Online`  |\n\n- Web: an order of [`Order`], see [R-1]\n- Shop: none\n\n[`Order`]: ../contexts/shop/model/Order.md\n[R-1]: R-1.md\n",
    ),
    ("normative/R-1.md", "# R-1: Shared tips\n\nA tip is shared.\n\n- status: deferred\n\nLater. // TODO: evenly? Proposed: yes\n"),
    ("knowledge/README.md", "# Knowledge\n\nWhat the shop knows.\n"),
    ("knowledge/KB-1.md", "# KB-1: Stock API\n\nThe stock is read live.\n\n- status: proposed\n\n> The stock comes from the store\n\n```json\n{ \"stock\": 3 }\n```\n\n> [!NOTE]\n> **Q-1**: is the stock live?\n> - decided_by: Maxim\n> - decided_on: 2026-12-01\n> - decision: yes\n"),
    ("contexts/README.md", "# Contexts\n\nThe areas of the shop.\n"),
    ("contexts/shop/README.md", "# shop\n\nSelling.\n\n- status: proposed\n"),
    ("contexts/shop/model/README.md", "# Model\n\nThe terms of selling.\n"),
    ("contexts/shop/uc/README.md", "# Use cases\n\nThe use cases of selling.\n"),
    (
        "contexts/shop/model/Order.md",
        "# Order\n\nWhat a customer buys.\n\n- status: proposed\n- type: Entity\n\nThe body of the order.\n\n## Rules\n\n### Order-BR-1: Never empty\n\nAn order has a line.\n\n- status: proposed\n\nE.g. one line.\n\n### Order-BR-2: Paid once\n\nAn order is paid once.\n\n- status: proposed\n",
    ),
    (
        "contexts/shop/model/Rate.md",
        "# Rate\n\nThe rates by market.\n\n- status: proposed\n- type: Lookup\n- key: market\n- fields:\n  - market: one of `North`, `South`\n  - rate: decimal, 2 decimal places\n\n| market  | rate |\n| ------- | ---- |\n| `North` | 1.00 |\n| `South` | 2.00 |\n",
    ),
    (
        "contexts/shop/uc/UC-1.md",
        "# UC-1: Pay an order\n\nThe customer pays.\n\n- status: proposed\n- precondition: The [`Order`] is open\n\nPaid by card only.\n\n## main\n\n1. System takes the payment\n\n- ending: success\n\n> [!CAUTION]\n> **Q-2**: which cards?\n> - owner: Maxim\n> - kind: ambiguity\n> - severity: high\n> - problem: two readings:\n>   - every card\n>   - Visa alone\n>   - …\n\n## Requirements\n\n### UC-1-R1: A receipt\n\nThe customer gets a receipt.\n\n- status: proposed\n\n- On screen: right away\n- Email: if asked\n\n[`Order`]: ../model/Order.md\n",
    ),
];

fn paragraph(text: &str) -> Block {
    Block::Paragraph(text.to_string())
}

fn bullets(texts: &[&str]) -> Block {
    Block::List { ordered: false, items: texts.iter().map(|text| ListItem { text: text.to_string(), children: Vec::new() }).collect() }
}

fn row(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|cell| cell.to_string()).collect()
}

#[test]
fn bodies_of_items() {
    let root: PathBuf = std::env::temp_dir().join(format!("uspecs-model-body-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in FILES {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("folder created");
        fs::write(file, text).expect("file written");
    }
    let model = Loader::new(&root).load();
    let body = |qid: &str| model.items[model.by_qid[qid]].body.clone();

    // A table, its link in its header, and a list whose bullets read as fields would, `- Web: …`, which are no fields after a blank line;
    // no link definition
    assert_eq!(
        body("BR-1"),
        [Block::Table { head: row(&["Channel", "[`Order`]"]), rows: vec![row(&["web", "`Online`"])] }, bullets(&["Web: an order of [`Order`], see [R-1]", "Shop: none"])]
    );
    assert_eq!(model.items[model.by_qid["BR-1"]].fields.len(), 1);
    // Its links are links of the item, as those of its description and its fields
    let linked: Vec<&str> = model.links_out[model.by_qid["BR-1"]].iter().map(|&link| model.items[model.links[link].to].qid.as_str()).collect();
    assert_eq!(linked, ["Order", "Order", "R-1"]);

    // A `// TODO` in a body is an open question of the item, and stays in its text, which the page marks
    assert_eq!(body("R-1"), [paragraph("Later. // TODO: evenly? Proposed: yes")]);
    let marks: Vec<(&str, Option<&str>)> = model.items[model.by_qid["R-1"]].questions.iter().map(|mark| (mark.text.as_str(), mark.proposed())).collect();
    assert_eq!(marks, [("evenly?", Some("yes"))]);

    // A quote stays a quote, and a decision is a block of its own, which no count of the open questions takes
    let kb = body("KB-1");
    assert_eq!(kb[..2], [Block::Quote(vec![paragraph("The stock comes from the store")]), Block::Code { info: "json".to_string(), lines: row(&["{ \"stock\": 3 }"]) }]);
    assert!(matches!(&kb[2], Block::Question(decision) if decision.decided() && decision.id.as_deref() == Some("Q-1") && decision.field("decision") == Some("yes")));
    // An open question after the steps of a path is of the path, with the readings of its ambiguity
    let path = &model.items[model.by_qid["UC-1-main"]].questions;
    assert_eq!(path.len(), 1);
    assert_eq!((path[0].id.as_deref(), path[0].severity(), path[0].readings().len()), (Some("Q-2"), Some(Severity::High), 3));
    assert_eq!(model.open_questions(), 2);

    // The body of an element ends at its `## Rules`, and that of a rule at the next rule
    assert_eq!(body("Order"), [paragraph("The body of the order.")]);
    assert_eq!(body("Order-BR-1"), [paragraph("E.g. one line.")]);
    assert!(body("Order-BR-2").is_empty());

    // The rows of a Lookup are its body
    assert_eq!(body("Rate"), [Block::Table { head: row(&["market", "rate"]), rows: vec![row(&["`North`", "1.00"]), row(&["`South`", "2.00"])] }]);

    // A use case has its body before its first path, and a UCRequirement after its fields; a path and a step have none
    assert_eq!(body("UC-1"), [paragraph("Paid by card only.")]);
    assert_eq!(body("UC-1-R1"), [bullets(&["On screen: right away", "Email: if asked"])]);
    assert!(body("UC-1-main").is_empty() && body("UC-1-1").is_empty());
    assert!(model.problems.is_empty(), "{:?}", model.problems);

    let _ = fs::remove_dir_all(&root);
}
