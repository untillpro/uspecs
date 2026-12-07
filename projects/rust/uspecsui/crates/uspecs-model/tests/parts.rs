//! The fields of a requirement of a use case and of a rule of an element, on a small specification written by the test: its upstreams with
//! their parts, its status, and `applies_in`, each a field of its own, apart from the fields of its owner, whose page draws them under it,
//! with its body; its links, the upstream marked, and the steps of its use case that cite it; the element of the rule holds the variation, as
//! BusinessRule-BR-3 lets a rule of an element name it then.

use std::fs;
use std::path::PathBuf;

use uspecs_model::{Block, Kind, Loader};

const FILES: [(&str, &str); 11] = [
    ("README.md", "---\nspecshub: 0.17\n---\n\n# Shop\n\nA small shop.\n\n- status: proposed\n"),
    ("origins/README.md", "# Origins\n\nWhere the items of the shop come from.\n"),
    ("origins/BRIEF.md", "# BRIEF: The brief of the shop\n\nWhat the shop is to do.\n\n- status: approved\n- type: ExternalSpec\n- kind: document\n"),
    ("variations/README.md", "# Variations\n\nWhere the shop behaves differently.\n"),
    ("variations/Market.md", "# Market\n\nThe country of a shop.\n\n- status: proposed\n- variants:\n  - North\n  - South\n"),
    ("contexts/README.md", "# Contexts\n\nThe areas of the shop.\n"),
    ("contexts/shop/README.md", "# shop\n\nSelling.\n\n- status: proposed\n"),
    ("contexts/shop/model/README.md", "# Model\n\nThe terms of selling.\n"),
    (
        "contexts/shop/model/Order.md",
        "# Order\n\nWhat a customer buys.\n\n- status: proposed\n- type: Entity\n- fields:\n  - market: [`Market`], where it is bought\n  - total: decimal, 2 decimal places\n\n\
         ## Rules\n\n### Order-BR-1: A total with tax\n\nIn the North, the total of an order holds its tax.\n\n\
         - upstreams:\n  - [BRIEF]\n    - part: §2, Prices\n- status: proposed\n- applies_in: [`Market`] `North`\n\nE.g. 10.00 and its tax, 2.00, a total of 12.00.\n\n\
         [`Market`]: ../../../variations/Market.md\n[BRIEF]: ../../../origins/BRIEF.md\n",
    ),
    ("contexts/shop/uc/README.md", "# Use cases\n\nThe use cases of selling.\n"),
    (
        "contexts/shop/uc/UC-1.md",
        "# UC-1: Pay an order\n\nThe customer pays.\n\n- status: proposed\n\n## main\n\n1. System takes the payment\n2. System shows a receipt\n\n- ending: success\n\n\
         ## 2a. In the North, the receipt shows the tax\n\n1. System shows a receipt with the tax ([UC-1-R1])\n\n- ending: success\n- applies_in: [`Market`] `North`\n\n\
         ## Requirements\n\n### UC-1-R1: A receipt with tax\n\nThe receipt shows the tax of the order.\n\n\
         - upstreams:\n  - [BRIEF]\n    - part: §3, Receipts\n- status: proposed\n- applies_in: [`Market`] `North`\n\n- On screen: right away\n- Email: if asked\n\n\
         [UC-1-R1]: #uc-1-r1-a-receipt-with-tax\n[BRIEF]: ../../../origins/BRIEF.md\n[`Market`]: ../../../variations/Market.md\n",
    ),
];

#[test]
fn fields_of_parts() {
    let root: PathBuf = std::env::temp_dir().join(format!("uspecs-model-parts-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in FILES {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("folder created");
        fs::write(file, text).expect("file written");
    }
    let model = Loader::new(&root).load();
    let at = |qid: &str| model.by_qid[qid];
    let keys = |qid: &str| model.items[at(qid)].fields.iter().map(|field| field.key.clone()).collect::<Vec<_>>();

    for (part, owner, part_of) in [("Order-BR-1", "Order", "§2, Prices"), ("UC-1-R1", "UC-1", "§3, Receipts")] {
        let item = &model.items[at(part)];
        assert_eq!(item.parent, Some(at(owner)), "{part} is of {owner}");
        assert_eq!(model.parts(at(owner)).filter(|&other| other == at(part)).count(), 1, "{part} among the parts of {owner}");
        // Its own fields, in their order, its upstreams with their parts, and `applies_in`, the variation and its variant
        assert_eq!(keys(part), ["upstreams", "status", "applies_in"], "the fields of {part}");
        let upstreams = item.field("upstreams").expect("its upstreams");
        assert_eq!(upstreams.children.len(), 1);
        assert_eq!(upstreams.children[0].text, "[BRIEF]");
        assert_eq!(upstreams.children[0].children.iter().map(|bullet| bullet.text.as_str()).collect::<Vec<_>>(), [format!("part: {part_of}")]);
        assert_eq!(item.status(), Some("proposed"));
        assert_eq!(item.field("applies_in").map(|field| field.value.as_str()), Some("[`Market`] `North`"));
        // Its links: its upstream, marked, and the variation where it holds
        let links: Vec<(&str, bool)> = model.links_out[at(part)].iter().map(|&link| (model.items[model.links[link].to].qid.as_str(), model.links[link].upstream)).collect();
        assert!(links.contains(&("BRIEF", true)), "{part} links its upstream: {links:?}");
        assert!(links.contains(&("Market", false)), "{part} links the variation: {links:?}");
        // The fields of its owner are its own, none of the part's
        assert!(model.items[at(owner)].field("applies_in").is_none(), "{owner} has no applies_in of its own");
    }
    assert!(model.items[at("Order-BR-1")].is_element_rule());

    // Its body, after its fields, which the page draws under it, from the file of its owner
    assert_eq!(model.items[at("Order-BR-1")].body, [Block::Paragraph("E.g. 10.00 and its tax, 2.00, a total of 12.00.".to_string())]);
    assert_eq!(model.items[at("Order-BR-1")].file, model.items[at("Order")].file);
    assert!(matches!(model.items[at("UC-1-R1")].body.as_slice(), [Block::List { ordered: false, items }] if items.len() == 2));

    // The steps of its use case that cite a requirement, where it applies, which its card names: here a step of an extension, which runs
    // where the requirement holds
    let cited: Vec<(&str, Kind, bool)> = model.links_in[at("UC-1-R1")]
        .iter()
        .map(|&link| (model.items[model.links[link].from].label.as_str(), model.items[model.links[link].from].kind, model.links[link].upstream))
        .collect();
    assert_eq!(cited, [("2a1", Kind::ActionStep, true)]);
    assert_eq!(model.top(model.links[model.links_in[at("UC-1-R1")][0]].from), at("UC-1"));
}
