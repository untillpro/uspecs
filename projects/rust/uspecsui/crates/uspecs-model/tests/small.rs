//! The parser on a small specification written by the test: its items, links both ways, states, problems, and a reload that reads
//! only the file that changed.

use std::fs;
use std::path::{Path, PathBuf};

use uspecs_model::{Kind, Loader};

const FILES: [(&str, &str); 27] = [
    (
        "README.md",
        "---\nspecshub: 0.14\n---\n\n# Shop\n\nA small shop.\n\n- status: proposed\n\n## Contents\n\n- [Goals](goals/README.md): goals\n- [Contexts](contexts/README.md): contexts\n",
    ),
    ("channels/README.md", "# Channels\n\nWhere customers reach the shop.\n"),
    ("channels/Web.md", "# Web: Web shop\n\nThe shop in a browser.\n\n- status: proposed\n"),
    ("design/README.md", "# Design\n\nHow the shop works.\n"),
    ("design/ds/base/README.md", "# Design system\n\nWhat the channels share.\n\n- type: HTMLDesignSystem\n- themes: light, dark\n- layouts: phone 390x844, tablet 820x1180\n\n- Colour: one accent\n"),
    ("design/ds/base/tokens.css", ":root {}\n"),
    // What the checker writes for readers, in a dot-folder that neither reads
    ("design/ds/base/.specshub/anatomy.js", "// the viewer\n"),
    ("design/ds/base/components/README.md", "# Components\n\nThe shared components.\n"),
    ("design/ds/base/components/Button.md", "# Button: Button\n\nA button.\n\n- status: proposed\n- tag: `shop-button`\n"),
    (
        "design/channels/README.md",
        "# Channels\n\nThe design of each channel.\n\n## Shop: the channels of the shop\n\n| Channel | Type | Design systems |\n| --- | --- | --- |\n| [`Web`](Web/README.md) | UIChannelDesign | base, extended |\n",
    ),
    (
        "design/channels/Web/README.md",
        "# Web\n\nOne page.\n\n- type: UIChannelDesign\n- ds: base\n- themes: dark, light, dark, none\n- layouts: tablet\n- start:\n  - [`Web/Order`], when the customer opens the shop\n",
    ),
    ("design/channels/Web/ds/README.md", "# Design system of Web\n\nThe components of the web shop.\n\n- frame: [`Web/Frame`]\n"),
    ("design/channels/Web/ds/components/README.md", "# Components\n\nThe components of the web shop.\n"),
    ("design/channels/Web/ds/components/Frame.md", "# Frame: Frame\n\nThe page around the shop.\n\n- status: proposed\n- tag: `web-frame`\n"),
    ("design/channels/Web/ic/README.md", "# Interaction contexts\n\nWhere customers do their tasks.\n"),
    (
        "design/channels/Web/ic/Order.md",
        "# Order\n\nWhere the customer pays.\n\n- status: proposed\n- supports: [UC-1-1]\n\n## Drawing\n\n### Open\n\n```html\n<web-frame><shop-button label=\"Pay [now]\"></shop-button></web-frame>\n```\n\n### Paid\n\n```html\n<web-frame><shop-button label=\"Paid\"></shop-button></web-frame>\n```\n\n## Parts\n\n- [`base/Button`]: pays the order, [UC-1-1]; shows [`Order`].total\n",
    ),
    ("goals/README.md", "# Goals\n\nWhat the shop is for.\n"),
    ("goals/G-1.md", "# G-1: Sell online\n\nCustomers buy online.\n\n- status: proposed\n"),
    ("normative/README.md", "# Normative\n\nThe rules of the shop.\n"),
    (
        "normative/AR-1.md",
        "# AR-1: Staff and orders\n\nWhat staff may do with orders.\n\n- status: proposed\n\n## Entity grants\n\n### AR-1-1: Staff sees orders\n\n- status: proposed\n- entities: [`Order`]\n- operations: see\n",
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
        [
            "G-1", "AR-1", "AR-1-1", "Web", "shop", "Order", "Order-BR-1", "UC-1", "UC-1-main", "UC-1-1", "UC-1-2", "UC-1-1a", "UC-1-1a1", "UC-2", "UC-2-main", "UC-2-1",
            "UC-2-2", "base/Button", "Web/Frame", "Web/Order"
        ]
    );
    assert_eq!(model.product.as_ref().map(|product| product.title.as_str()), Some("Shop"));
    assert_eq!(model.product.as_ref().and_then(|product| product.specshub.as_deref()), Some("0.14"));

    let item = |qid: &str| model.by_qid[qid];
    // The grant of an AccessRule is a part of it, as a step is of its use case
    assert_eq!(model.items[item("AR-1-1")].kind, Kind::EntityGrant);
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

    // A DesignItem is always qualified by its channel or the name of its design system, and leaves the Entity of the same ID as it is
    let order = item("Web/Order");
    assert_eq!(model.items[order].kind, Kind::InteractionContext);
    assert_eq!(model.items[item("Order")].kind, Kind::ModelElement);
    assert_eq!(model.resolve("`Web/Order`"), Some(order));
    // Its named drawings, a `###` each under `## Drawing`, in their order
    let drawings: Vec<(Option<&str>, &str)> = model.items[order].drawings.iter().map(|drawing| (drawing.name.as_deref(), drawing.html.as_str())).collect();
    assert_eq!(drawings, [(Some("Open"), "<web-frame><shop-button label=\"Pay [now]\"></shop-button></web-frame>"), (Some("Paid"), "<web-frame><shop-button label=\"Paid\"></shop-button></web-frame>")]);
    let part = &model.items[order].parts[0];
    assert_eq!((part.component.as_str(), part.does.as_str(), part.steps.as_slice()), ("base/Button", "pays the order", &["UC-1-1".to_string()][..]));
    assert_eq!(part.shows.as_deref(), Some("[`Order`].total"));
    // The step that the interaction context supports; the start of the channel design, in its index, links nothing of the model
    let from = |to: &str| -> Vec<&str> { model.links_in[item(to)].iter().map(|&link| model.items[model.links[link].from].qid.as_str()).collect() };
    assert!(from("UC-1-1").contains(&"Web/Order"));
    assert!(from("Web/Order").is_empty());
    // The channel design, its design system, its themes, and the frame of its extension, which are no items
    let design = model.channel_design("Web").expect("the channel design");
    assert_eq!((design.folder.as_str(), design.field("type").map(|field| field.value.as_str())), ("design/channels/Web", Some("UIChannelDesign")));
    assert_eq!(design.field("start").map(|field| field.children.len()), Some(1));
    let system = model.system_of("Web").expect("the design system");
    assert_eq!((system.folder.as_str(), system.names("themes")), ("design/ds/base", vec!["light".to_string(), "dark".to_string()]));
    assert_eq!(system.body.len(), 1);
    // Its layouts, each with the size of its screen, and the one the channel opens in
    assert_eq!(system.layouts().iter().map(|layout| (layout.name.as_str(), layout.size)).collect::<Vec<_>>(), [("phone", Some((390, 844))), ("tablet", Some((820, 1180)))]);
    // The channel offers those it names alone, in its order, each once, of those of its design system, with their sizes
    assert_eq!(model.layouts_of("Web").iter().map(|layout| (layout.name.as_str(), layout.size)).collect::<Vec<_>>(), [("tablet", Some((820, 1180)))]);
    assert_eq!(model.themes_of("Web"), ["dark", "light"]);
    assert_eq!(model.frame_of("Web").map(|(of, frame)| (of.folder.as_str(), frame.value.as_str())), Some(("design/channels/Web/ds", "[`Web/Frame`]")));
    // The groups of the channel designs, as the checker writes them
    let channels = &model.indexes[model.index_by_path["design/channels"]];
    assert_eq!(channels.groups.iter().map(|group| (group.path.as_str(), group.keys.clone())).collect::<Vec<_>>(), [("design/channels/shop", vec!["Web".to_string()])]);
    assert!(model.index_by_path.contains_key("design/channels/Web/ic"));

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
