//! The products of a specification hub, such as a repository of specifications: the subfolders of a folder of products, each a TypePRD product with a
//! model of its own; a folder that is one product is a hub of one. An item is named by its product and its qualified ID, `shop:UC-3`,
//! and a group of the tree by its product and its path, `shop:actors/guests`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use uspecs_model::Model;

/// The collections of a product, one of which, with a README, makes a folder a product.
const COLLECTIONS: [&str; 10] = ["origins", "goals", "actors", "channels", "model", "normative", "constraints", "journeys", "contexts", "verification"];

/// Whether a folder is a TypePRD product: a README, and one of the collections of a product at least.
pub fn is_product(folder: &Path) -> bool {
    folder.join("README.md").is_file() && COLLECTIONS.iter().any(|collection| folder.join(collection).is_dir())
}

/// The subfolders of a folder that are products, in the order of their names.
fn product_folders(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut found: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).filter(|path| path.is_dir() && is_product(path)).collect();
    found.sort();
    found
}

/// The folder whose products a window shows, for the folder it was opened on: that folder, when it is a product or holds products; its
/// `products/`, when that holds them, as a repository of specifications has its products.
pub fn home(folder: &Path) -> PathBuf {
    if !is_product(folder) && product_folders(folder).is_empty() {
        let under = folder.join("products");
        if !product_folders(&under).is_empty() {
            return under;
        }
    }
    folder.to_path_buf()
}

/// The products of a home: the home itself when it is a product, or when it holds none, as any folder opened before; else its
/// subfolders that are products.
pub fn products(home: &Path) -> Vec<PathBuf> {
    if is_product(home) {
        return vec![home.to_path_buf()];
    }
    let found = product_folders(home);
    if found.is_empty() { vec![home.to_path_buf()] } else { found }
}

/// The products read, each a model of its own, in the order of their names.
#[derive(Debug)]
pub struct Hub {
    pub products: Vec<Arc<Model>>,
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
    fn keys() {
        assert_eq!(split("shop:UC-3"), ("shop", "UC-3"));
        assert_eq!(split("shop:payment/Payment"), ("shop", "payment/Payment"));
        assert_eq!(split("UC-3"), ("", "UC-3"));
        assert_eq!(qualify("UC-3", "shop"), "shop:UC-3");
        assert_eq!(qualify("crm:UC-3", "shop"), "crm:UC-3");
    }
}
