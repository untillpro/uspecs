//! Reads a SpecsHub specification into a model, with no UI: its items, their fields, and the links between them both ways.
//!
//! The reading mirrors the loader of `uspecs.py` of the uspecs-specshub skill, line by line, so that both find the same items.

mod approved;
mod build;
mod contradictions;
mod design;
mod hub;
mod identifiers;
pub mod issue;
mod load;
mod md;
mod model;
mod parse;
mod products;
mod progress;
pub mod question;
mod relations;
pub mod text;

pub use contradictions::Contradiction;
pub use design::{Design, DesignOf, Layout};
pub use hub::{repositories_of, HubChecker, Repository};
pub use load::{hub_config, hub_index, Loader, HUB_CONFIG};
pub use parse::GENERATED;
pub use md::{blocks, natural, slug, Block, Bullet, ListItem};
pub use model::{
    version_key, Container, Drawing, Feature, Field, Glossary, Group, Index, Item, Kind, Link, Model, Outcome, Part, Problem, Product, StateRow, Stats, TakenGlossary, Target, Term, SPECSHUB,
};
pub use products::{hub_alone, product_folders};
pub use progress::{Check, GoalProgress, Progress, UseCaseProgress};
pub use question::{Question, Severity};
pub use relations::Reference;
