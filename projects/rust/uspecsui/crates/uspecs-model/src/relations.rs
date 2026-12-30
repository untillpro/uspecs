//! How the elements of the models relate, from their owners and the types of their fields: which element each is a part of, and which
//! entities each entity links; and which goal each goal refines.

use std::collections::HashMap;

use crate::md::{labels, Bullet};
use crate::model::{Container, Kind, Model};
use crate::text::attribute;

/// The entity that another one links by its fields, e.g. the `Article` of an `OrderLine`, with the names of the fields that link it, one
/// inside a value object by its path, `lines.article`; whether one is always linked, and whether many can be.
#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    pub to: usize,
    pub fields: Vec<String>,
    pub required: bool,
    pub many: bool,
}

/// A field of an element whose type names other elements.
struct Held {
    path: String,
    to: Vec<usize>,
    required: bool,
    many: bool,
}

impl Model {
    /// The elements that an element is under, in the model of its Context or of the product: the one that it is a part of first, then the
    /// one over that, up to one that is a part of none (Item-BR-3); likewise the goals that a goal refines, and the requirements that a
    /// requirement refines, but for one that refines two or more, which is under none, see [`Model::shared`].
    pub fn over(&self, item: usize) -> Vec<usize> {
        std::iter::successors(self.under.get(&item).copied(), |over| self.under.get(over).copied()).collect()
    }

    /// The whole that an element is a part of, or the goal, or the requirement, at the top of those that one refines, the last over it; the item itself when
    /// it is a part of none.
    pub fn whole(&self, item: usize) -> usize {
        self.over(item).last().copied().unwrap_or(item)
    }

    /// Works out how the elements relate, once the items are linked.
    pub(crate) fn relate(&mut self) {
        let elements: Vec<usize> = (0..self.items.len()).filter(|&item| self.items[item].kind == Kind::ModelElement).collect();
        let fields: HashMap<usize, Vec<Held>> = elements.iter().map(|&element| (element, self.held(element))).collect();
        for &element in &elements {
            let Some(over) = self.part_of(element, &fields) else { continue };
            // Owners in a circle, a problem that the checker finds, leave the last of them under none
            if over != element && !self.over(over).contains(&element) {
                self.under.insert(element, over);
            }
        }
        for item in (0..self.items.len()).filter(|&item| matches!(self.items[item].kind, Kind::ProductGoal | Kind::ProductRequirement)) {
            let refined = self.refined_by(item);
            // Items in a circle, an error of `uspecs.py`, are each under the first that it names, but the last of them, as owners are
            if refined.len() > 1 && !self.in_a_circle(item) {
                self.shared.insert(item);
            } else if let Some(&over) = refined.first().filter(|&&over| !self.over(over).contains(&item)) {
                self.under.insert(item, over);
            }
        }
        for &entity in elements.iter().filter(|&&element| self.items[element].is_entity()) {
            let mut found = Vec::new();
            self.reach(entity, &fields, &Held { path: String::new(), to: vec![entity], required: true, many: false }, &mut vec![entity], &mut found);
            self.references.insert(entity, found);
        }
    }

    /// The goals that a goal refines, or the requirements that a requirement refines: those of its own kind that it names as its
    /// upstreams, each once, itself not counted.
    fn refined_by(&self, item: usize) -> Vec<usize> {
        let mut refined = Vec::new();
        for link in self.links_out[item].iter().map(|&link| &self.links[link]) {
            if link.upstream && link.to != item && self.items[link.to].kind == self.items[item].kind && !refined.contains(&link.to) {
                refined.push(link.to);
            }
        }
        refined
    }

    /// Whether a goal, or a requirement, refines itself, through those that it refines, at any distance.
    fn in_a_circle(&self, item: usize) -> bool {
        let mut seen = self.refined_by(item);
        let mut at = 0;
        while at < seen.len() {
            let next: Vec<usize> = self.refined_by(seen[at]).into_iter().filter(|over| !seen.contains(over)).collect();
            seen.extend(next);
            at += 1;
        }
        seen.contains(&item)
    }

    /// The element that an element is a part of, in its own model: of an entity, its owner; of a value object, the one element that holds
    /// it by a field, when no other does.
    fn part_of(&self, element: usize, fields: &HashMap<usize, Vec<Held>>) -> Option<usize> {
        let over = if self.items[element].is_entity() {
            self.owners(element)
        } else if self.items[element].element_type() == Some("ValueObject") {
            fields.iter().filter(|&(&holder, held)| holder != element && held.iter().any(|field| field.to.contains(&element))).map(|(&holder, _)| holder).collect()
        } else {
            return None;
        };
        let &[over] = over.as_slice() else { return None };
        let container = &self.items[element].container;
        (*container != Container::None && *container == self.items[over].container).then_some(over)
    }

    /// The entities that the `owner` of an entity names.
    fn owners(&self, entity: usize) -> Vec<usize> {
        self.items[entity].field("owner").map_or(Vec::new(), |owner| labels(&owner.value).into_iter().filter_map(|label| self.resolve(label)).collect())
    }

    /// The fields of an element whose type names elements, with those inside a value object that a field writes out in place.
    fn held(&self, element: usize) -> Vec<Held> {
        let mut held = Vec::new();
        if let Some(fields) = self.items[element].field("fields") {
            self.held_by(&fields.children, "", true, false, &mut held);
        }
        held
    }

    fn held_by(&self, fields: &[Bullet], prefix: &str, required: bool, many: bool, held: &mut Vec<Held>) {
        for bullet in fields {
            let Some(field) = attribute(&bullet.text) else { continue };
            let path = format!("{prefix}{}", field.name);
            let required = required && !matches!(field.mark, Some('?' | '*'));
            let many = many || matches!(field.mark, Some('+' | '*'));
            if field.holds.starts_with("[`") {
                let to: Vec<usize> = labels(&field.holds).into_iter().filter_map(|label| self.resolve(label)).collect();
                // One of several types is not always the one
                let required = required && to.len() == 1;
                held.push(Held { path, to, required, many });
            } else if field.holds.is_empty() {
                self.held_by(&bullet.children, &format!("{path}."), required, many, held);
            }
        }
    }

    /// Adds the entities that the elements named by a field link, each once, through the value objects on the way; but not the owner of the
    /// entity that the trail starts with, nor what it owns. The first call names that entity itself.
    fn reach(&self, from: usize, fields: &HashMap<usize, Vec<Held>>, by: &Held, trail: &mut Vec<usize>, found: &mut Vec<Reference>) {
        for field in by.to.iter().filter_map(|element| fields.get(element)).flatten() {
            let path = if by.path.is_empty() { field.path.clone() } else { format!("{}.{}", by.path, field.path) };
            let (required, many) = (by.required && field.required, by.many || field.many);
            for &to in &field.to {
                if self.items[to].is_entity() {
                    if self.owners(to).contains(&from) || self.owners(from).contains(&to) {
                        continue;
                    }
                    match found.iter_mut().find(|reference| reference.to == to) {
                        Some(reference) => {
                            reference.required |= required;
                            reference.many |= many;
                            if !reference.fields.contains(&path) {
                                reference.fields.push(path.clone());
                            }
                        }
                        None => found.push(Reference { to, fields: vec![path.clone()], required, many }),
                    }
                } else if !trail.contains(&to) {
                    trail.push(to);
                    self.reach(from, fields, &Held { path: path.clone(), to: vec![to], required, many }, trail, found);
                    trail.pop();
                }
            }
        }
    }
}
