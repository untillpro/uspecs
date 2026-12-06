//! The parser on the groups of the folders of items, the Features of the `.feature` files, and the glossary, of specifications written
//! by the test: one whose README.md files group their items as the format has it, and one that breaks each rule of groups and of the
//! glossary.

use std::fs;
use std::path::{Path, PathBuf};

use uspecs_model::Loader;

const ROOT: &str = "---\nspecshub: 0.16\n---\n\n# Shop\n\nA small shop.\n\n- status: proposed\n";

const GROUPED: [(&str, &str); 18] = [
    ("README.md", ROOT),
    ("channels/README.md", "# Channels\n\nWhere customers reach the shop.\n\n## Online: the channels on the web\n\n| ID      | Name     |\n| ------- | -------- |\n| [`Web`] | Web shop |\n"),
    ("channels/Web.md", "# Web: Web shop\n\nThe shop in a browser.\n\n- status: proposed\n- kind: ui\n"),
    (
        "normative/README.md",
        "# Normative\n\nThe rules of the shop.\n\n## Ungrouped\n\n| ID     | Type | Name  | Status   |\n| ------ | ---- | ----- | -------- |\n| [BR-3] | Rule | Three | proposed |\n\n\
         ## POS: what the shop takes from the POS\n\nThe POS sends the orders.\n\n| ID     | Type | Name | Status   |\n| ------ | ---- | ---- | -------- |\n| [BR-1] | Rule | One  | proposed |\n\n\
         ### Kitchen orders: what the kitchen gets\n\n| ID     | Type | Name | Status   |\n| ------ | ---- | ---- | -------- |\n| [BR-2] | Rule | Two  | proposed |\n\n\
         #### Bar orders: what the bar gets\n\n| ID     | Type | Name | Status   |\n| ------ | ---- | ---- | -------- |\n| [BR-4] | Rule | Four | proposed |\n\n\
         ## Payment: how customers pay\n\n| ID    | Type        | Name | Status   |\n| ----- | ----------- | ---- | -------- |\n| [R-1] | Requirement | Pay  | proposed |\n",
    ),
    ("normative/BR-1.md", "# BR-1: One\n\nRule one, of a [tab](../glossary.md#tab).\n\n- status: proposed\n"),
    ("normative/BR-2.md", "# BR-2: Two\n\nRule two.\n\n- status: proposed\n"),
    ("normative/BR-3.md", "# BR-3: Three\n\nRule three.\n\n- status: proposed\n"),
    ("normative/BR-4.md", "# BR-4: Four\n\nRule four.\n\n- status: proposed\n"),
    ("normative/R-1.md", "# R-1: Pay\n\nThe customer pays.\n\n- status: proposed\n"),
    ("contexts/README.md", "# Contexts\n\nThe areas of the shop.\n\n- [`shop`] Selling\n"),
    ("contexts/shop/README.md", "# shop\n\nSelling.\n\n- status: proposed\n"),
    (
        "contexts/shop/verification/README.md",
        "# Verification\n\nThe Scenarios of selling.\n\n## Ungrouped\n\n| ID                           | Name   |\n| ---------------------------- | ------ |\n| [UC-2.feature](UC-2.feature) | Refund |\n\n\
         ## Paying: the Scenarios of paying\n\n| ID                           | Name         |\n| ---------------------------- | ------------ |\n| [UC-1.feature](UC-1.feature) | Pay an order |\n",
    ),
    (
        "contexts/shop/verification/UC-1.feature",
        "Feature: Pay an order\n\n  @SC-1 @proposed @nfr\n  Scenario: The customer pays\n    Given an open order\n    When the customer pays\n    Then the order is paid\n    And a receipt is sent\n\n\
         \x20 @SC-2 @approved\n  Scenario: The card is declined\n    Given an open order\n    When the card is declined\n    Then the order stays open\n",
    ),
    ("contexts/shop/verification/UC-2.feature", "Feature: Refund\n\n  @SC-3 @proposed\n  Scenario: A refund\n    Given a paid order\n    Then it is refunded\n"),
    ("glossary.md", "# Glossary\n\nThe important terms.\n\n## Product\n\n### Tab\n\nAn open bill of a table.\n\n## shop\n\n### Receipt\n\nWhat the customer gets.\n"),
    ("goals/README.md", "# Goals\n\nWhat the shop is for.\n"),
    ("goals/G-1.md", "# G-1: Sell online\n\nCustomers buy online.\n\n- status: proposed\n"),
    ("actors/README.md", "# Actors\n\nWho acts.\n"),
];

const BROKEN: [(&str, &str); 9] = [
    ("README.md", ROOT),
    ("channels/README.md", "# Channels\n\nWhere customers reach the shop.\n"),
    ("channels/Web.md", "# Web: Web shop\n\nThe shop in a browser.\n\n- status: proposed\n- kind: ui\n"),
    // Lines: 7 a `###` under a section the checker writes, 9 a header with no description, 14 a row of no item, 16 a `####` within no `###`, 20
    // a row of an item in a group before, 22 the path of the group before
    (
        "normative/README.md",
        "# Normative\n\nThe rules.\n\n## Ungrouped\n\n### Orphan: a group under a section that the checker writes\n\n## POS\n\n\
         | ID     | Type | Name | Status   |\n| ------ | ---- | ---- | -------- |\n| [BR-1] | Rule | One  | proposed |\n| [BR-9] | Rule | None | proposed |\n\n\
         #### Deep: a group too deep\n\n## Payment: how customers pay\n\n| [BR-1] | Rule | One | proposed |\n\n## PAYMENT: how customers pay again\n",
    ),
    // Line 3: a link to no heading of the glossary
    ("normative/BR-1.md", "# BR-1: One\n\nRule one, of a [tab](../glossary.md#nothing).\n\n- status: proposed\n"),
    // Line 5: a group of a folder that has a subfolder
    ("actors/README.md", "# Actors\n\nWho acts.\n\n## Staff: the people of the shop\n"),
    ("actors/guests/README.md", "# Guests\n\nThe guests.\n"),
    // Lines: 1 the title, 3 a term before any section, 13 a term twice, 17 a term with no entry, 19 a term that a LanguageItem names, 23
    // a section of no context, 25 a section twice
    (
        "glossary.md",
        "# Terms\n\n### Early\n\nA term before any section.\n\n## Product\n\n### Tab\n\nAn open bill.\n\n### tab\n\nAn open bill again.\n\n### Empty\n\n\
         ### Webs\n\nThe web shops.\n\n## Nowhere\n\n## Product\n",
    ),
    ("goals/README.md", "# Goals\n\nWhat the shop is for.\n"),
];

fn write_spec(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("folder created");
        fs::write(file, text).expect("file written");
    }
}

fn spec_folder(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("uspecs-model-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    root
}

#[test]
fn groups_and_features() {
    let root = spec_folder("grouped");
    write_spec(&root, &GROUPED);
    let model = Loader::new(&root).load();
    let problems: Vec<String> = model.problems.iter().map(|p| format!("{}:{}: {}: {}", p.file, p.line, p.rule, p.message)).collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let item = |qid: &str| model.by_qid[qid];

    // The groups of normative/, a `###` within a `##`, and a `####` within the `###`, each with its name as written, what it holds, its path, and the items of its rows
    let normative = &model.indexes[model.index_by_path["normative"]];
    let tops: Vec<(&str, &str, &str)> = normative.groups.iter().map(|group| (group.name.as_str(), group.description.as_str(), group.path.as_str())).collect();
    assert_eq!(tops, [("POS", "what the shop takes from the POS", "normative/pos"), ("Payment", "how customers pay", "normative/payment")]);
    let pos = &normative.groups[0];
    assert_eq!(pos.keys, ["BR-1"]);
    assert_eq!(pos.text, ["The POS sends the orders."]);
    assert_eq!(pos.groups[0].path, "normative/pos/kitchen-orders");
    assert_eq!(pos.groups[0].keys, ["BR-2"]);
    assert_eq!(pos.groups[0].groups[0].path, "normative/pos/kitchen-orders/bar-orders");
    assert_eq!(pos.groups[0].groups[0].keys, ["BR-4"]);
    assert_eq!(normative.groups[1].keys, ["R-1"]);
    // An item is in the innermost group whose rows name it, or in its folder, in no group
    assert_eq!(model.place_of(item("BR-1")), "normative/pos");
    assert_eq!(model.place_of(item("BR-2")), "normative/pos/kitchen-orders");
    assert_eq!(model.place_of(item("BR-3")), "normative");
    assert_eq!(model.place_of(item("BR-4")), "normative/pos/kitchen-orders/bar-orders");
    let (index, group) = model.group("normative/pos/kitchen-orders").expect("the group");
    assert_eq!((index.path.as_str(), group.name.as_str()), ("normative", "Kitchen orders"));
    // A row by the qualified ID of a LanguageItem, in backticks
    assert_eq!(model.place_of(item("Web")), "channels/online");

    // The Features, which are no items, each with its Scenarios; a `.feature` file in a group by its row, by the name of the file
    assert_eq!(model.items.len(), 11);
    let features: Vec<(&str, &str, usize)> =
        model.features.iter().map(|feature| (model.files[feature.file].as_str(), feature.name.as_str(), feature.scenarios.len())).collect();
    assert_eq!(features, [("contexts/shop/verification/UC-1.feature", "Pay an order", 2), ("contexts/shop/verification/UC-2.feature", "Refund", 1)]);
    assert_eq!(model.place_of_file(model.features[0].file), "contexts/shop/verification/paying");
    assert_eq!(model.place_of_file(model.features[1].file), "contexts/shop/verification");
    assert_eq!(model.feature_of(item("SC-2")), Some(0));
    assert_eq!(model.features[0].scenarios, [item("SC-1"), item("SC-2")]);
    let paying = &model.indexes[model.index_by_path["contexts/shop/verification"]].groups[0];
    assert_eq!((paying.path.as_str(), paying.keys.as_slice()), ("contexts/shop/verification/paying", &["UC-1.feature".to_string()][..]));

    // A Scenario keeps its steps as written, and whether it is of a non-functional requirement
    let paid = &model.items[item("SC-1")];
    assert_eq!(paid.steps, ["Given an open order", "When the customer pays", "Then the order is paid", "And a receipt is sent"]);
    assert!(paid.nfr);
    let declined = &model.items[item("SC-2")];
    assert_eq!(declined.steps, ["Given an open order", "When the card is declined", "Then the order stays open"]);
    assert!(!declined.nfr);

    // The terms of the glossary, by their sections
    let terms: Vec<(&str, Option<&str>)> =
        model.glossary.as_ref().expect("the glossary").terms.iter().map(|term| (term.name.as_str(), term.section.as_deref())).collect();
    assert_eq!(terms, [("Tab", Some("Product")), ("Receipt", Some("shop"))]);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rules_of_groups_and_the_glossary() {
    let root = spec_folder("broken");
    write_spec(&root, &BROKEN);
    let model = Loader::new(&root).load();
    let rules = ["Group-", "Grouped-", "Glossary-", "Term-"];
    let problems: Vec<(&str, usize, &str)> =
        model.problems.iter().filter(|p| rules.iter().any(|rule| p.rule.starts_with(rule))).map(|p| (p.file.as_str(), p.line, p.rule.as_str())).collect();
    assert_eq!(
        problems,
        [
            ("actors/README.md", 5, "Grouped-BR-3"),
            ("glossary.md", 1, "Glossary-BR-1"),
            ("glossary.md", 3, "Glossary-BR-1"),
            ("glossary.md", 13, "Term-BR-1"),
            ("glossary.md", 17, "Term-BR-1"),
            ("glossary.md", 19, "Term-BR-2"),
            ("glossary.md", 23, "Glossary-BR-1"),
            ("glossary.md", 25, "Glossary-BR-1"),
            ("normative/BR-1.md", 3, "Glossary-BR-2"),
            ("normative/README.md", 7, "Group-BR-1"),
            ("normative/README.md", 9, "Group-BR-2"),
            ("normative/README.md", 14, "Grouped-BR-1"),
            ("normative/README.md", 16, "Group-BR-1"),
            ("normative/README.md", 20, "Grouped-BR-1"),
            ("normative/README.md", 22, "Group-BR-3"),
        ]
    );
    // The row of no item names it, and the second row of an item says it is once
    let rows: Vec<&str> = model.problems.iter().filter(|p| p.rule == "Grouped-BR-1").map(|p| p.message.as_str()).collect();
    assert!(rows[0].ends_with("[BR-9]") && rows[1].starts_with("BR-1 "), "{rows:?}");

    let _ = fs::remove_dir_all(&root);
}
