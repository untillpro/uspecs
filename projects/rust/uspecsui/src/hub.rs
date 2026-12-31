//! The products of a specifications hub, such as a repository of specifications: the subfolders of a folder of products, each a SpecsHub product with a
//! model of its own; a folder that is one product is a hub of one. An item is named by its product and its qualified ID, `shop:UC-3`,
//! and a group of the tree by its product and its path, `shop:actors/guests`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use uspecs_model::{hub_index, Model};

use crate::workspace::{self, Workspace};

/// The collections of a product, one of which, with a README, makes a folder a product.
const COLLECTIONS: [&str; 10] = ["origins", "goals", "actors", "channels", "model", "knowledge", "normative", "journeys", "contexts", "verification"];

/// Whether a folder is a SpecsHub product: its index, `_index.md`, or a README, as a format before 0.20 has it, and one of the
/// collections of a product at least.
pub fn is_product(folder: &Path) -> bool {
    (folder.join("_index.md").is_file() || folder.join("README.md").is_file()) && COLLECTIONS.iter().any(|collection| folder.join(collection).is_dir())
}

/// The subfolders of a folder that are products, in the order of their names.
fn product_folders(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut found: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).filter(|path| path.is_dir() && is_product(path)).collect();
    found.sort();
    found
}

/// Where a folder may keep its products, tried in this order: `products/`, as a repository of specifications has them, and `specs/products/`, as a repo of
/// code has them beside its code, as uspecsui does.
const HOMES: [&str; 2] = ["products", "specs/products"];

/// The folder whose products a window shows, for the folder it was opened on: that folder, when it is a product or holds products; else
/// the first of its `products/` and `specs/products/` that holds them.
pub fn home(folder: &Path) -> PathBuf {
    // A folder in a specifications hub opens the specifications hub whole, its products, its Library, its deliverables, and its projects
    if let Some(root) = workspace::root_of(folder) {
        return root;
    }
    if !is_product(folder) && product_folders(folder).is_empty() {
        let mut unders = HOMES.iter().map(|home| folder.join(home.split('/').collect::<PathBuf>()));
        if let Some(under) = unders.find(|under| !product_folders(under).is_empty()) {
            return under;
        }
    }
    folder.to_path_buf()
}

/// The products of a home: the home itself when it is a product; else its subfolders that are products, none when it holds none.
pub fn products(home: &Path) -> Vec<PathBuf> {
    if let Some(config) = workspace::config_of(home) {
        let mut found = Vec::new();
        let alone = uspecs_model::hub_alone(home);
        for folder in &config.products {
            let folder = home.join(folder);
            // As the checker finds them, by the index of the hub; those of an older hub, whose indexes may not be renamed yet, by
            // their folders
            let named = uspecs_model::product_folders(&folder, hub_index(home));
            if !named.is_empty() || alone {
                found.extend(named);
            } else if is_product(&folder) {
                found.push(folder);
            } else {
                found.extend(product_folders(&folder));
            }
        }
        return found;
    }
    if is_product(home) {
        return vec![home.to_path_buf()];
    }
    product_folders(home)
}

/// The products read, each a model of its own, in the order of their names.
#[derive(Debug)]
pub struct Hub {
    pub products: Vec<Arc<Model>>,
    /// The specifications hub, when the folder is in one: its Library, its deliverables, and its projects.
    pub workspace: Option<Arc<Workspace>>,
    /// The deliverables of each product, with the channels of the product each provides, from its `deliverables.md`.
    pub delivered: Vec<Delivered>,
}

/// A deliverable that a product runs on, by its ID, and the channels of the product it provides, by their IDs, as a line of
/// `## Deliverables` of its `deliverables.md` names them after `; channels:`.
#[derive(Clone, Debug, PartialEq)]
pub struct Delivered {
    pub product: String,
    pub deliverable: String,
    pub channels: Vec<String>,
}

/// The deliverables of every product, read from the `deliverables.md` of each that has one.
pub fn delivered(products: &[Arc<Model>]) -> Vec<Delivered> {
    products
        .iter()
        .filter_map(|model| std::fs::read_to_string(model.root.join("deliverables.md")).ok().map(|text| parse_delivered(&name_of(model), &text)))
        .flatten()
        .collect()
}

/// The lines of `## Deliverables` of a `deliverables.md`: `- [<ID>](<file>): <what it does>; channels: <Channel>, ...`.
pub fn parse_delivered(product: &str, text: &str) -> Vec<Delivered> {
    let mut found = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title.trim() == "Deliverables";
            continue;
        }
        let Some(rest) = line.strip_prefix("- [").filter(|_| inside) else { continue };
        let Some((deliverable, after)) = rest.split_once(']') else { continue };
        let channels = after
            .rsplit_once("; channels:")
            .map(|(_, names)| names.split(',').map(|name| name.trim().trim_matches('`').to_string()).filter(|name| !name.is_empty()).collect())
            .unwrap_or_default();
        found.push(Delivered { product: product.to_string(), deliverable: deliverable.trim().to_string(), channels });
    }
    found
}

impl Hub {
    /// A product by its name; the first, for an empty name.
    pub fn product(&self, name: &str) -> Option<&Arc<Model>> {
        if name.is_empty() {
            return self.products.first();
        }
        self.products.iter().find(|model| name_of(model) == name)
    }

    /// The product of a key, and what is its own in the key: `shop` and `UC-3` for `shop:UC-3`.
    pub fn resolve<'a>(&self, key: &'a str) -> Option<(&Arc<Model>, &'a str)> {
        let (name, local) = split(key);
        self.product(name).map(|model| (model, local))
    }

    /// An item by its key: its product, and its place in the model of the product.
    pub fn item(&self, key: &str) -> Option<(&Arc<Model>, usize)> {
        let (model, qid) = self.resolve(key)?;
        model.by_qid.get(qid).map(|&index| (model, index))
    }
}

/// The name of a product, the name of its folder, which its keys begin with.
pub fn name_of(model: &Model) -> String {
    model.root.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// The key of an item: its product and its qualified ID.
pub fn key_of(model: &Model, index: usize) -> String {
    format!("{}:{}", name_of(model), model.items[index].qid)
}

/// A key split into its product and what is its own in the key; a key with no product, as the state of `0.3.0` has them, has an
/// empty product.
pub fn split(key: &str) -> (&str, &str) {
    key.split_once(':').unwrap_or(("", key))
}

/// A key that names its product: as it is, when it does; else with the product before it, as a key of a product opened alone that the
/// state of a build before this one kept.
pub fn qualify(key: &str, product: &str) -> String {
    if key.contains(':') { key.to_string() } else { format!("{product}:{key}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delivered_channels() {
        let text = "# Deliverables\n\n## Overview\n\n- [not](a.md): in the overview\n\n## Deliverables\n\n- [ordering-server](../../deliverables/ordering-server.md): takes the orders; channels: TableQR, `PaymentWebhook`\n- [ordering-lib](../../deliverables/ordering-lib.md): shared code\n";
        let found = parse_delivered("ordering", text);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].deliverable, "ordering-server");
        assert_eq!(found[0].channels, ["TableQR", "PaymentWebhook"]);
        assert!(found[1].channels.is_empty());
    }

    #[test]
    fn keys() {
        assert_eq!(split("shop:UC-3"), ("shop", "UC-3"));
        assert_eq!(split("shop:payment/Payment"), ("shop", "payment/Payment"));
        assert_eq!(split("UC-3"), ("", "UC-3"));
        assert_eq!(qualify("UC-3", "shop"), "shop:UC-3");
        assert_eq!(qualify("crm:UC-3", "shop"), "crm:UC-3");
    }

    /// Makes a product in a folder: a README and one collection.
    fn product(folder: &Path) {
        std::fs::create_dir_all(folder.join("goals")).unwrap();
        std::fs::write(folder.join("README.md"), "# A product\n").unwrap();
    }

    #[test]
    fn homes() {
        let root = std::env::temp_dir().join(format!("uspecsui-homes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);

        // One product, and a folder of products, open as they are
        let one = root.join("one");
        product(&one);
        assert_eq!(home(&one), one);
        let hub = root.join("hub");
        product(&hub.join("a"));
        assert_eq!(home(&hub), hub);

        // A repo of specs, with products/, and a repo of code, with specs/products/
        let specs = root.join("specs-repo");
        product(&specs.join("products/a"));
        assert_eq!(home(&specs), specs.join("products"));
        let code = root.join("code-repo");
        product(&code.join("specs/products/a"));
        assert_eq!(home(&code), code.join("specs/products"));
        assert_eq!(home(&code.join("specs")), code.join("specs").join("products"));

        // Both: products/ first
        product(&code.join("products/b"));
        assert_eq!(home(&code), code.join("products"));

        // Neither: the folder as it is
        let empty = root.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert_eq!(home(&empty), empty);

        std::fs::remove_dir_all(&root).unwrap();
    }
}
