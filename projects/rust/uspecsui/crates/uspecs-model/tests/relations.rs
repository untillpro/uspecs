//! How the elements of the models relate, of a specification written by the test: which element each is a part of, and which entities each
//! entity links, by which fields, and how many.

use std::fs;
use std::path::PathBuf;

use uspecs_model::{Loader, Model};

const ROOT: &str = "---\nspecshub: 0.29\n---\n\n# Shop\n\nA small shop.\n\n- status: proposed\n";

/// The elements of two Contexts, each its path under `contexts/`, its type, and its other fields.
const ELEMENTS: [(&str, &str, &str); 16] = [
    ("sales/model/Cart", "Entity", "- fields:\n  - total: [`Money`]\n  - lines*: [`CartLine`]\n"),
    ("sales/model/CartLine", "Entity", "- owner: [`Cart`]\n- fields:\n  - cart: [`Cart`]\n  - article: [`Article`]\n"),
    // A value object that two elements hold
    ("sales/model/Money", "ValueObject", "- fields:\n  - amount: decimal\n  - currency: [`Currency`]\n"),
    (
        "sales/model/Order",
        "Entity",
        "- fields:\n  - total: [`Money`]\n  - status: [`OrderStatus`]\n  - guest?: [`Guest`], who orders\n  - closed_by: [`Guest`]\n  - paid_by: [`Guest`] | [`Table`]\n  - previous?: [`Order`]\n  - notes*: the words of the guest\n    - by: [`Waiter`]\n",
    ),
    ("sales/model/OrderLine", "Entity", "- owner: [`Order`]\n- fields:\n  - article: [`Article`]\n  - options*: [`OrderOption`]\n  - moved_to?: [`CartLine`]\n"),
    ("sales/model/OrderOption", "ValueObject", "- fields:\n  - choice: [`Choice`]\n  - parts*: [`OrderOption`]\n"),
    ("sales/model/OrderStatus", "Enum", "- values: Open, Paid\n"),
    ("sales/model/Table", "Entity", ""),
    // A value object that an element of another Context alone holds, and one that none does
    ("sales/model/Allergen", "ValueObject", "- fields:\n  - name: string(20)\n"),
    ("sales/model/Unused", "ValueObject", "- fields:\n  - name: string(20)\n"),
    // Owners in a circle
    ("sales/model/Egg", "Entity", "- owner: [`Hen`]\n"),
    ("sales/model/Hen", "Entity", "- owner: [`Egg`]\n"),
    ("menu/model/Article", "Entity", "- fields:\n  - allergens*: [`Allergen`]\n  - choices+: [`Choice`]\n"),
    ("menu/model/Choice", "Entity", ""),
    ("menu/model/Currency", "Lookup", ""),
    // An owner in another Context
    ("menu/model/Guest", "Entity", "- owner: [`Table`]\n"),
];

fn shop(name: &str) -> (PathBuf, Model) {
    let root = std::env::temp_dir().join(format!("uspecs-model-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let mut files: Vec<(String, String)> = vec![("_index.md".into(), ROOT.into()), ("contexts/_index.md".into(), "# Contexts\n\nThe areas of the shop.\n".into())];
    for context in ["sales", "menu"] {
        files.push((format!("contexts/{context}/_index.md"), format!("# {context}\n\nAn area.\n\n- status: proposed\n")));
        files.push((format!("contexts/{context}/model/_index.md"), "# Model\n\nThe terms of the area.\n".into()));
    }
    files.push(("contexts/menu/model/Waiter.md".into(), "# Waiter\n\nWho writes it down.\n\n- status: proposed\n- type: Entity\n".into()));
    for (path, kind, fields) in ELEMENTS {
        let id = path.rsplit('/').next().expect("a name");
        files.push((format!("contexts/{path}.md"), format!("# {id}\n\nAn element.\n\n- status: proposed\n- type: {kind}\n{fields}")));
    }
    for (path, text) in files {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("folder created");
        fs::write(file, text).expect("file written");
    }
    let model = Loader::new(&root).load();
    (root, model)
}

#[test]
fn the_parts_of_a_whole() {
    let (root, model) = shop("parts-of-a-whole");
    let over = |qid: &str| -> Vec<&str> { model.over(model.by_qid[qid]).into_iter().map(|over| model.items[over].qid.as_str()).collect() };
    assert_eq!(over("CartLine"), ["Cart"]);
    assert_eq!(over("OrderLine"), ["Order"]);
    // Held by the line alone, and by itself, which does not count
    assert_eq!(over("OrderOption"), ["OrderLine", "Order"]);
    assert_eq!(model.items[model.whole(model.by_qid["OrderOption"])].qid, "Order");
    for none in ["Cart", "Order", "Table", "Money", "OrderStatus", "Allergen", "Unused", "Guest", "Article"] {
        assert!(over(none).is_empty(), "{none} is under {:?}", over(none));
        assert_eq!(model.whole(model.by_qid[none]), model.by_qid[none]);
    }
    // Owners in a circle: the first is under the second, which is under none
    assert_eq!(over("Egg"), ["Hen"]);
    assert!(over("Hen").is_empty());
    fs::remove_dir_all(&root).expect("folder removed");
}

#[test]
fn the_entities_that_an_entity_links() {
    let (root, model) = shop("links-of-entities");
    let links = |qid: &str| -> Vec<(&str, String, bool, bool)> {
        model.references[&model.by_qid[qid]].iter().map(|link| (model.items[link.to].qid.as_str(), link.fields.join(", "), link.required, link.many)).collect()
    };
    // Neither its owner nor what it owns, though its fields link them
    assert_eq!(links("Cart"), []);
    assert_eq!(links("CartLine"), [("Article", "article".into(), true, false)]);
    // The fields that link the same entity on one line, one of two types not always the one; itself; and a value object written in place
    assert_eq!(
        links("Order"),
        [
            ("Guest", "guest, closed_by, paid_by".into(), true, false),
            ("Table", "paid_by".into(), false, false),
            ("Order", "previous".into(), false, false),
            ("Waiter", "notes.by".into(), false, true)
        ]
    );
    // Through a value object, held many times, and that holds itself; and a part of another whole
    assert_eq!(links("OrderLine"), [("Article", "article".into(), true, false), ("Choice", "options.choice".into(), false, true), ("CartLine", "moved_to".into(), false, false)]);
    assert_eq!(links("Article"), [("Choice", "choices".into(), true, true)]);
    // Only an entity links
    assert!(!model.references.contains_key(&model.by_qid["Money"]));
    fs::remove_dir_all(&root).expect("folder removed");
}
