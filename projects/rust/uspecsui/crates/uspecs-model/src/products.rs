//! The products that a hub names, and the version of the format that it names for them, as `hub_file.py` of the uspecs-specshub skill reads them.

use std::fs;
use std::path::{Path, PathBuf};

use crate::hub::yaml::{self, Value};
use crate::load::{hub_config, hub_index};
use crate::model::{version_key, Model, Problem, Product, SPECSHUB};

/// The folders that a product has right under it, its collections, its design, and its own rules, as `ROOT_ENTRIES` of the checker.
const FOLDERS: [&str; 13] =
    ["origins", "goals", "actors", "channels", "variations", "model", "knowledge", "normative", "journeys", "contexts", "verification", "design", "spec-rules"];
/// The first version whose `hub.yml` alone names the version of the format, and no product of the hub.
const HUB_ALONE: &str = "0.38";
/// The first version that `uspecs.py fix` raises; a specification of an older one is migrated by hand.
const FIRST_RAISED: &str = "0.20";

/// The version of the format that a hub names for all its specifications, empty when it names none or a wrong one, which the checks of the hub report;
/// `read` is false when its file could not be read, so that nobody knows which folders it names.
struct HubVersion {
    config: String,
    version: String,
    read: bool,
}

/// The products of a path of `products:` of `hub.yml`, by the name of the index of its hub: the folder itself, when its index has a purpose, or when
/// its subfolders with an index are all folders that a product has, none a product itself, by a purpose; else its subfolders with an index, a new
/// product with nothing else too, in the order of their names. A folder whose index alone is there and cannot be read is a product, whose load then
/// says so.
pub fn product_folders(path: &Path, index: &str) -> Vec<PathBuf> {
    let name = |path: &Path| path.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let entries = fs::read_dir(path).into_iter().flatten().flatten().map(|entry| entry.path());
    let mut subs: Vec<PathBuf> = entries.filter(|sub| !name(sub).starts_with('.') && sub.join(index).is_file()).collect();
    subs.sort();
    // None when the index cannot be read
    let has_purpose = |folder: &Path| {
        fs::read(folder.join(index)).ok().map(|bytes| String::from_utf8_lossy(&bytes).lines().any(|line| line.starts_with("- purpose:")))
    };
    let of_product = !subs.is_empty() && subs.iter().all(|sub| FOLDERS.contains(&name(sub).as_str()) && has_purpose(sub) != Some(true));
    if path.join(index).is_file() && (of_product || has_purpose(path).unwrap_or(subs.is_empty())) { vec![path.to_path_buf()] } else { subs }
}

/// The version that the hub of a product names; none when no hub names the folder as a product.
fn hub_version_of(product: &Path) -> Option<HubVersion> {
    // The hub is above the folder as it is named, which may be a link to a folder outside the hub; else above the folder itself, when the link is
    // outside it
    let named_as = std::path::absolute(product).ok()?;
    let product = product.canonicalize().ok()?;
    let (root, file) = named_as.ancestors().chain(product.ancestors()).find_map(|root| hub_config(root).map(|file| (root, file)))?;
    let name = file.file_name()?.to_string_lossy().into_owned();
    let Some(config) = fs::read_to_string(&file).ok().and_then(|text| yaml::parse(&text).ok()) else {
        return Some(HubVersion { config: name, version: String::new(), read: false });
    };
    let Value::List(paths) = &config.get("products")?.value else { return None };
    let index = hub_index(root);
    let named = paths.iter().filter_map(|path| match path {
        yaml::Item::Text(path) if !path.is_empty() => Some(root.join(path.trim_matches('/'))),
        _ => None,
    });
    let mut folders = named.flat_map(|path| product_folders(&path, index));
    folders.find(|folder| folder.canonicalize().is_ok_and(|folder| folder == product))?;
    Some(HubVersion { config: name, version: version_of(&config), read: true })
}

/// The version that a `hub.yml` names, empty when it names none or a wrong one.
fn version_of(config: &yaml::Config) -> String {
    match config.get("specshub").map(|entry| &entry.value) {
        Some(Value::Text(version)) if version_key(version).is_some() => version.clone(),
        _ => String::new(),
    }
}

/// Whether the hub of a root is at 0.38 or later, whose products are those of [`product_folders`] alone.
pub fn hub_alone(root: &Path) -> bool {
    let config = hub_config(root).and_then(|file| fs::read_to_string(file).ok()).and_then(|text| yaml::parse(&text).ok());
    config.is_some_and(|config| version_key(&version_of(&config)) >= version_key(HUB_ALONE))
}

/// Sets the version of the product, that of its hub, or, when no hub names it, that of its frontmatter, and reports what is wrong with it (BR-29); on
/// each load, as `hub.yml` may have changed while no file of the product did. A newer version is read as far as this parser can.
pub(crate) fn set_version(root: &Path, model: &mut Model) {
    let Some(product) = &mut model.product else { return };
    let newer = |version: &str| version_key(version) > version_key(SPECSHUB);
    // A version that `uspecs.py fix` does not take out: a newer one, or one too old for it, which is migrated by hand first
    let kept = |version: &str| newer(version) || version_key(version).is_some_and(|key| Some(key) < version_key(FIRST_RAISED));
    let hub = hub_version_of(root);
    // What the frontmatter of the product names, when no hub names a version for it
    let own = |product: &Product| match &product.specshub {
        Some(version) if newer(version) => Some((2, format!("SpecsHub {version}, and uspecsui reads {SPECSHUB}; update uspecsui to read it"))),
        Some(version) if version_key(version).is_some() => None,
        _ => Some((1, format!("the root index starts with frontmatter that names the version of the format it is written in, `specshub: {SPECSHUB}`, between two `---` lines"))),
    };
    let problem = match &hub {
        None => own(product),
        // What is wrong is in `hub.yml`, which the checks of the hub report
        Some(hub) if !hub.read => None,
        Some(hub) if newer(&hub.version) => Some((1, format!("its hub names SpecsHub {}, and uspecsui reads {SPECSHUB}; update uspecsui to read it", hub.version))),
        Some(_) if product.specshub.as_deref().is_some_and(kept) => own(product),
        // Nor what is missing, or wrong, there
        Some(hub) if hub.version.is_empty() => None,
        Some(hub) if version_key(&hub.version) >= version_key(HUB_ALONE) => {
            let remedy = |alone: bool| if alone { "run `uspecs.py fix`" } else { "it has more than the version, so take it out by hand" };
            let message = |alone: bool| format!("a product of a hub has no frontmatter, as `{}` names the version of the format; {}", hub.config, remedy(alone));
            product.only_version.map(|alone| (1, message(alone)))
        }
        // A product of a hub before 0.38 may name its version, until the hub is migrated
        Some(_) if product.specshub.is_none() => None,
        Some(_) => own(product),
    };
    // The version of a product newer than this parser stays, so that its page marks it
    let named_newer = product.specshub.as_deref().is_some_and(newer);
    if let Some(hub) = hub.filter(|hub| !hub.version.is_empty() && !named_newer) {
        product.specshub = Some(hub.version);
    }
    let file = product.file;
    if let Some((line, message)) = problem {
        model.problems.push(Problem { file: model.files[file].clone(), line, rule: "BR-29".to_string(), message });
    }
}
