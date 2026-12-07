//! The inline links of a text, `[text](target)`, on a small specification written by the test: what each opens, its target resolved
//! from the file that holds it, as `check.py` resolves the links of a file; and that they are no links of the model, as `check.py` counts
//! none.

use std::fs;
use std::path::PathBuf;

use uspecs_model::text::{segments, Segment};
use uspecs_model::{Block, Loader, Target};

const FILES: [(&str, &str); 13] = [
    ("README.md", "---\nspecshub: 0.17\n---\n\n# Shop\n\nA small shop.\n\n- status: proposed\n"),
    ("glossary.md", "# Glossary\n\nThe important terms.\n\n## Product\n\n### Tab\n\nAn open bill of a table.\n\n## shop\n\n### Receipt\n\nWhat the customer gets.\n"),
    // What `check.py --fix` writes for readers, which the loader does not read
    (".overview.md", "# Overview\n"),
    ("normative/README.md", "# Rules and requirements\n\nThe rules of the shop, by [the use cases](../contexts/shop/uc) they hold in.\n"),
    (
        "normative/BR-1.md",
        "# BR-1: Links\n\nEvery kind of inline link.\n\n- status: proposed\n\n\
         - A term, [tab](../glossary.md#tab), a section, [the terms of the shop](../glossary.md#shop), and [the glossary](../glossary.md)\n\
         - A page outside, [Article 5](https://example.com/gdpr#art_5), and a mail, [write](mailto:shop@example.com)\n\
         - A Feature, [`UC-1.feature`](../contexts/shop/verification/UC-1.feature)\n\
         - A folder, [the use cases](../contexts/shop/uc/README.md), and [the use cases](../contexts/shop/uc/)\n\
         - An item, [paying](../contexts/shop/uc/UC-1.md), [the receipt](../contexts/shop/uc/UC-1.md#uc-1-r1-a-receipt), and [selling](../contexts/shop/README.md)\n\
         - The product, [the shop](../README.md), and what the model does not read, [the overview](../.overview.md)\n",
    ),
    ("contexts/README.md", "# Contexts\n\nThe areas of the shop.\n"),
    ("contexts/shop/README.md", "# shop\n\nSelling.\n\n- status: proposed\n"),
    ("contexts/shop/uc/README.md", "# Use cases\n\nThe use cases of selling.\n"),
    (
        "contexts/shop/uc/UC-1.md",
        "# UC-1: Pay an order\n\nThe customer pays.\n\n- status: proposed\n\n## main\n\n1. System takes the payment\n\n- ending: success\n\n\
         ## Requirements\n\n### UC-1-R1: A receipt\n\nThe customer gets a receipt.\n\n- status: proposed\n\nAt the end of [the main path](#main).\n",
    ),
    ("contexts/shop/verification/README.md", "# Verification\n\nThe Scenarios of selling.\n"),
    ("contexts/shop/verification/UC-1.feature", "Feature: Pay an order\n\n  @SC-1 @proposed\n  Scenario: The customer pays\n    Given an open order\n    Then it is paid\n"),
    ("goals/README.md", "# Goals\n\nWhat the shop is for.\n"),
    ("actors/README.md", "# Actors\n\nWho acts.\n"),
];

/// The inline links of the texts of a body, each by its text and its target as written.
fn inline_links(model: &uspecs_model::Model, blocks: &[Block]) -> Vec<(String, String)> {
    let mut texts: Vec<String> = Vec::new();
    for block in blocks {
        match block {
            Block::Paragraph(text) => texts.push(text.clone()),
            Block::List { items, .. } => texts.extend(items.iter().map(|item| item.text.clone())),
            _ => {}
        }
    }
    texts
        .iter()
        .flat_map(|text| segments(model, text))
        .filter_map(|segment| match segment {
            Segment::Inline { text, target } => Some((text, target)),
            _ => None,
        })
        .collect()
}

#[test]
fn inline_links_open_their_targets() {
    let root: PathBuf = std::env::temp_dir().join(format!("uspecs-model-links-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in FILES {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("folder created");
        fs::write(file, text).expect("file written");
    }
    let model = Loader::new(&root).load();
    let problems: Vec<String> = model.problems.iter().map(|p| format!("{}:{}: {}: {}", p.file, p.line, p.rule, p.message)).collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let item = |qid: &str| model.by_qid[qid];

    // Each link of the body of BR-1, from its file, normative/BR-1.md
    let rule = &model.items[item("BR-1")];
    let opened: Vec<(String, Target)> = inline_links(&model, &rule.body).into_iter().map(|(text, target)| (text, model.target(rule.file, &target))).collect();
    let expected: Vec<(&str, Target)> = vec![
        // A term of the glossary, by its place among its terms; a section, by its name; the glossary, at its top
        ("tab", Target::Term(0)),
        ("the terms of the shop", Target::Section("shop".to_string())),
        ("the glossary", Target::Glossary),
        // A page outside opens in the browser, and a URL of another scheme is not opened
        ("Article 5", Target::Web("https://example.com/gdpr#art_5".to_string())),
        ("write", Target::Unknown("mailto:shop@example.com".to_string())),
        ("`UC-1.feature`", Target::Feature(0)),
        // A folder, by its README.md or by itself
        ("the use cases", Target::Folder("contexts/shop/uc".to_string())),
        ("the use cases", Target::Folder("contexts/shop/uc".to_string())),
        // An item, by its file, at the heading that its anchor names, and a context, by its README.md
        ("paying", Target::Item(item("UC-1"))),
        ("the receipt", Target::Item(item("UC-1-R1"))),
        ("selling", Target::Item(item("shop"))),
        ("the shop", Target::Product),
        // A file that the model does not read, by its path from the root
        ("the overview", Target::Unknown(".overview.md".to_string())),
    ];
    let expected: Vec<(String, Target)> = expected.into_iter().map(|(text, target)| (text.to_string(), target)).collect();
    assert_eq!(opened, expected);

    // An anchor in the file itself, from the body of a UCRequirement
    let requirement = &model.items[item("UC-1-R1")];
    let own: Vec<Target> = inline_links(&model, &requirement.body).into_iter().map(|(_, target)| model.target(requirement.file, &target)).collect();
    assert_eq!(own, [Target::Item(item("UC-1-main"))]);

    // From the text of the index of a folder, by its README.md
    assert_eq!(model.target(model.file_by_path["normative/README.md"], "../contexts/shop/uc"), Target::Folder("contexts/shop/uc".to_string()));
    // A file that is not there at all, by its path from the root
    assert_eq!(model.target(rule.file, "../design/ds/tokens.css"), Target::Unknown("design/ds/tokens.css".to_string()));

    // An inline link is no link of the model, as check.py counts none: the item that holds it links nothing by it
    assert!(model.links.is_empty(), "{} links", model.links.len());

    let _ = fs::remove_dir_all(&root);
}
