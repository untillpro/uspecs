//! The identifiers in the text (BR-8), as `test_identifiers.py` tests them in `uspecs.py`: an item named by its ID is its link, `[R-UX-1]`; a
//! part of a source names its source by its link in its line, `[PRD], R-QR-5` or `R-QR-5 of [PRD]`; a word of the form of the ID of an item
//! names one, unless its line links an origin, or it is in backticks.
//!
//! Each test copies the example of the skill, the hub `examples/shop`, to a folder of its own, writes a sentence into the text of `BR-2` of the
//! product `ordering`, whose upstream is the part `R-QR-5` of the origin `PRD`, and loads the product.

use std::fs;
use std::path::{Path, PathBuf};

use uspecs_model::Loader;

const RULE: &str = "normative/BR-2.md";

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("folder created");
    for entry in fs::read_dir(from).expect("folder read") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a type").is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("file copied");
        }
    }
}

/// The messages of BR-8 in `BR-2.md` once the sentence is in its body, after its fields.
fn check(name: &str, sentence: &str) -> Vec<String> {
    let example: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../.claude/skills/uspecs-specshub/examples/shop");
    let hub = std::env::temp_dir().join(format!("uspecs-model-identifiers-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&hub);
    copy(&example, &hub);
    let product = hub.join("specs/products/ordering");
    let path = product.join(RULE);
    let text = fs::read_to_string(&path).expect("BR-2 read").replace("\r\n", "\n");
    let (head, definitions) = text.split_once("\n[PRD]:").expect("the definition of PRD");
    fs::write(&path, format!("{head}\n{sentence}\n\n[PRD]:{definitions}[R-UX-1]: R-UX-1.md\n")).expect("BR-2 written");
    let model = Loader::new(&product).load();
    let _ = fs::remove_dir_all(&hub);
    model.problems.iter().filter(|p| p.rule == "BR-8" && p.file == RULE).map(|p| p.message.clone()).collect()
}

#[test]
fn links_and_parts_with_their_source() {
    let found = check("fine", "As [R-UX-1] shows the cart, [PRD], R-QR-5, keeps the tab open, as R-QR-5 of [PRD] says; `UC-9` is an example.");
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn an_item_written_bare() {
    let found = check("item", "As R-UX-1 shows the cart.");
    assert!(found.len() == 1 && found[0].contains("R-UX-1 is an item"), "{found:?}");
}

#[test]
fn a_part_with_no_source() {
    let found = check("part", "The tab stays open, as R-QR-5 says.");
    assert!(found.len() == 1 && found[0].contains("R-QR-5 is a part of [PRD]"), "{found:?}");
}

#[test]
fn an_id_that_names_no_item() {
    let found = check("none", "As R-UX-99 says.");
    assert!(found.len() == 1 && found[0].contains("names none"), "{found:?}");
}
