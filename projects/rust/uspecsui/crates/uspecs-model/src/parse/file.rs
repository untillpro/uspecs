//! The reading of one file by its role: the Product, the groups of a folder, an item file, a Context, and a use case, each item with
//! its fields, its parts, and its links, and the problems found on the way.

use super::*;

impl File<'_> {
    fn lines(&self) -> &[String] {
        &self.doc.lines
    }

    pub(super) fn problem(&mut self, line: usize, rule: &'static str, message: impl Into<String>) {
        self.problems.push((line, rule, message.into()));
    }

    fn check_title(&mut self) -> Option<Section> {
        let sections = &self.doc.sections;
        if sections.first().is_none_or(|first| first.level != 1) {
            self.problem(1, "BR-14", "a file starts with its `#` title");
            return None;
        }
        let extra: Vec<usize> = sections[1..].iter().filter(|section| section.level == 1).map(|section| section.line).collect();
        for line in extra {
            self.problem(line, "BR-14", "a file has one `#` title");
        }
        Some(self.doc.sections[0].clone())
    }

    /// The ID and the name of the title of an item: `<ID>: <name>`, or the ID alone.
    fn split_title(&mut self, section: &Section) -> (String, Option<String>) {
        let (id, name) = match section.title.split_once(": ") {
            Some((id, name)) => (id.to_string(), Some(name.trim().to_string()).filter(|name| !name.is_empty())),
            None => (section.title.clone(), None),
        };
        if id.contains(' ') {
            self.problem(section.line, "SpecificationItem-BR-4", "the title of an item is `<ID>: <name>`, or its ID alone");
        }
        (id, name)
    }

    fn make_item(&mut self, section: &Section, kind: Kind) -> usize {
        let (id, name) = self.split_title(section);
        let mut item = Item::new(kind, id, section.line);
        item.name = name;
        item.anchor = Some(section.anchor.clone());
        item.end = section.end;
        self.read_fields(section, &mut item);
        item.questions = questions_of(&self.lines()[section.line - 1..section.end], section.line);
        self.items.push(item);
        self.items.len() - 1
    }

    /// The description and the fields of an item, and its body, the lines after them up to the end of its section, as `item_head` of
    /// `uspecs.py` ends them.
    fn read_fields(&mut self, section: &Section, item: &mut Item) {
        let (description, bullets, after) = md::item_head(self.lines(), section);
        item.description = description;
        item.body = md::blocks(&self.lines()[after.min(section.end)..section.end]);
        for bullet in bullets {
            let Some(caps) = FIELD_TEXT.captures(&bullet.text) else {
                self.problem(bullet.line, "SpecificationItem-BR-7", "a field is written `- field: value`");
                continue;
            };
            let key = caps[1].to_string();
            let value = caps.get(2).map_or("", |value| value.as_str()).trim().to_string();
            if item.field(&key).is_some() {
                self.problem(bullet.line, "SpecificationItem-BR-7", format!("`{key}` is written twice"));
                continue;
            }
            if key == "upstreams" {
                item.upstreams = upstreams(&value, &bullet);
            }
            item.fields.push(Field { key, value, line: bullet.line, children: bullet.children });
        }
    }

    pub(super) fn product(&mut self, front: Option<&[(String, String)]>) {
        let Some(title) = self.check_title() else { return };
        let mut item = Item::new(Kind::Context, "", title.line);
        self.read_fields(&title, &mut item);
        // The version of the format that the frontmatter names, against the one this parser reads (BR-29); a newer one is read as far as
        // this parser can
        let specshub = front.and_then(|front| front.iter().rev().find(|(key, _)| key == "specshub")).map(|(_, version)| version.clone());
        match specshub.as_deref().map(|version| (version, version_key(version))) {
            None | Some((_, None)) => self.problem(
                1,
                "BR-29",
                format!("the root README.md starts with frontmatter that names the version of the format it is written in, `specshub: {SPECSHUB}`, between two `---` lines"),
            ),
            Some((version, Some(key))) if Some(key) > version_key(SPECSHUB) => {
                self.problem(2, "BR-29", format!("SpecsHub {version}, and uspecsui reads {SPECSHUB}; update uspecsui to read it"));
            }
            Some(_) => {}
        }
        self.product = Some(Product { title: title.title.clone(), description: item.description, fields: item.fields, file: 0, specshub });
        let extra: Vec<usize> = self.doc.sections[1..].iter().filter(|section| !(section.level == 2 && section.title.eq_ignore_ascii_case("Contents"))).map(|section| section.line).collect();
        for line in extra {
            self.problem(line, "BR-19", "the root README.md holds the Product and its `## Contents`");
        }
    }

    /// The groups of the README.md of a folder of items, a Grouped: every `##` section but those the checker writes, the `###` within
    /// one, and the `####` within a `###`, with the rows placed in them. A group is `Name: description` (Group-BR-2), three levels at most
    /// (Group-BR-1), its path unique among the groups beside it (Group-BR-3); and a folder has groups or subfolders, not both (Grouped-BR-3).
    pub(super) fn groups(&mut self, subfolders: bool) -> Vec<Placed> {
        let mut groups: Vec<Placed> = Vec::new();
        // The open group of each level, `##` first, by its place among the groups beside it; a section the checker writes closes them all
        let mut open: Vec<usize> = Vec::new();
        for section in self.doc.sections.iter().skip(1).cloned() {
            if section.level == 2 && GENERATED.contains(&section.title.as_str()) {
                open.clear();
                continue;
            }
            if section.level > GROUP_LEVELS {
                let message = "a group is a `##` header of the README.md, a `###` within one, or a `####` within a `###`; no group is deeper";
                self.problem(section.line, "Group-BR-1", message);
                continue;
            }
            let depth = section.level.saturating_sub(2);
            if depth > open.len() {
                let (inner, outer) = ("#".repeat(section.level), "#".repeat(section.level - 1));
                self.problem(section.line, "Group-BR-1", format!("a `{inner}` group is within a `{outer}` group; a section the checker writes holds none"));
                continue;
            }
            let (name, description) = match GROUP_HEADING.captures(&section.title) {
                Some(caps) => (caps[1].to_string(), caps[2].to_string()),
                None => {
                    self.problem(section.line, "Group-BR-2", "the header of a group is its name, `: `, and what it holds, e.g. `## POS: what the product takes from the POS`");
                    (section.title.clone(), String::new())
                }
            };
            let (rows, text) = self.rows(&section);
            let group = Placed { name, description, path: group_path(&section.title), line: section.line, text, rows, groups: Vec::new() };
            open.truncate(depth);
            let siblings: &mut Vec<Placed> = open.iter().fold(&mut groups, |siblings, &at| &mut siblings[at].groups);
            if siblings.iter().any(|other| other.path == group.path) {
                let message = format!("another group within the same group or folder has the path `{}`, its name in kebab-case", group.path);
                self.problem(section.line, "Group-BR-3", message);
            }
            siblings.push(group);
            open.push(siblings.len() - 1);
        }
        if let (true, Some(first)) = (subfolders, groups.first()) {
            let line = first.line;
            self.problem(line, "Grouped-BR-3", "a folder holds groups or subfolders, not both; make the groups subfolders, or the subfolders groups");
        }
        groups
    }

    /// The rows of the table of a group, but its header and the line under it, each with what its first cell names; and the other lines
    /// of its section, such as a paragraph before its table, with no blank line at either end.
    fn rows(&self, section: &Section) -> (Vec<Row>, Vec<String>) {
        let mut rows = Vec::new();
        let mut text: Vec<String> = Vec::new();
        for index in section.start..section.end {
            let line = &self.lines()[index];
            if !line.trim_start().starts_with('|') {
                text.push(line.clone());
                continue;
            }
            let cell = first_cell(line);
            if cell.chars().all(|char| matches!(char, '-' | ':' | ' ')) || cell == "ID" || cell == "Feature" || cell == "Channel" {
                continue;
            }
            let key = row_key(&cell);
            rows.push(Row { line: index + 1, cell, key });
        }
        while text.first().is_some_and(|line| line.trim().is_empty()) {
            text.remove(0);
        }
        while text.last().is_some_and(|line| line.trim().is_empty()) {
            text.pop();
        }
        (rows, text)
    }

    pub(super) fn item_file(&mut self, kind: Kind, container: Container, types: Option<&[Kind]>) {
        let Some(title) = self.check_title() else { return };
        let index = self.make_item(&title, kind);
        let lines = self.lines().len();
        let item = &mut self.items[index];
        item.anchor = None;
        item.end = lines;
        item.container = container;
        if self.stem != self.items[index].id {
            self.problem(title.line, "BR-13", "the file of an item is named by its ID");
        }
        if let Some(types) = types {
            let said = self.items[index].element_type().map(str::to_string);
            match types.iter().find(|kind| Some(kind.name()) == said.as_deref()) {
                Some(kind) => self.items[index].kind = *kind,
                None => {
                    let names: Vec<&str> = types.iter().map(|kind| kind.name()).collect();
                    let id = self.items[index].id.clone();
                    self.problem(title.line, "BR-24", format!("the file of {id} says its type in `- type:`, one of: {}", names.join(", ")));
                }
            }
        }
        // The own rules of a ModelElement, under `## Rules`, the entity grants of an AccessRule, under `## Entity grants`, and the channel
        // grants of a Channel, under `## Channel grants`, a `###` item each; the
        // drawing and the parts of an InteractionContext, and its named drawings, a `###` each under `## Drawing`
        let mut in_rules = false;
        let mut in_grants = false;
        let mut in_drawing = false;
        for section in self.doc.sections[1..].iter().cloned() {
            if section.level == 2 {
                in_drawing = kind == Kind::InteractionContext && section.title == "Drawing";
            }
            if kind == Kind::InteractionContext && section.level == 2 && (section.title == "Drawing" || section.title == "Parts") || in_drawing && section.level == 3 {
                self.design_section(&section, index);
            } else if kind == Kind::ModelElement && !in_rules && section.level == 2 && section.title == "Rules" {
                in_rules = true;
            } else if in_rules && section.level == 3 {
                let rule = self.make_item(&section, Kind::BusinessRule);
                self.items[rule].parent = Some(index);
            } else if kind == Kind::AccessRule && !in_grants && section.level == 2 && section.title == "Grants" {
                self.problem(section.line, "AccessRule-BR-1", "the grants of an AccessRule are under `## Entity grants`, since 0.19");
                in_grants = true;
            } else if (kind == Kind::AccessRule && section.title == "Entity grants" || kind == Kind::Channel && section.title == "Channel grants") && !in_grants && section.level == 2 {
                in_grants = true;
            } else if in_grants && section.level == 3 {
                let grant = self.make_item(&section, if kind == Kind::AccessRule { Kind::EntityGrant } else { Kind::ChannelGrant });
                self.items[grant].parent = Some(index);
            } else {
                self.problem(
                    section.line,
                    "BR-16",
                    "the file of an item holds its title, its description, its fields, and its body; a ModelElement adds `## Rules`, a `###` rule each, an AccessRule `## Entity grants`, a `###` entity grant each, a Channel `## Channel grants`, a `###` channel grant each, and an InteractionContext `## Drawing`, with a `###` per named drawing when it has them, and `## Parts`",
                );
            }
        }
        if kind == Kind::AccessRule && !in_grants {
            self.problem(title.line, "AccessRule-BR-1", "an AccessRule holds `## Entity grants`, with a `###` entity grant each");
        }
    }

    /// `## Drawing` of an InteractionContext, or a named drawing, a `###` under it, each with its first `html` block, or its `## Parts`, a
    /// bullet each.
    fn design_section(&mut self, section: &Section, item: usize) {
        let lines = &self.lines()[section.start..section.end];
        if section.title == "Drawing" || section.level == 3 {
            let opening = lines.iter().position(|line| line.trim() == "```html");
            let closing = opening.and_then(|opening| lines.iter().skip(opening + 1).position(|line| line.trim() == "```").map(|at| opening + 1 + at));
            if let (Some(opening), Some(closing)) = (opening, closing) {
                let html = lines[opening + 1..closing].join("\n");
                let name = (section.level == 3).then(|| section.title.clone());
                self.items[item].drawings.push(Drawing { name, html, line: section.line });
            }
            return;
        }
        let Some(first) = lines.iter().position(|line| line.starts_with("- ")) else { return };
        let (bullets, _) = md::parse_bullets(self.lines(), section.start + first, section.end);
        let parts: Vec<Part> = bullets.iter().filter_map(part).collect();
        self.items[item].parts.extend(parts);
    }

    pub(super) fn context(&mut self, name: &str) {
        let Some(title) = self.check_title() else { return };
        if title.title != name {
            self.problem(title.line, "Context-BR-1", "the title of a context is its ID, the name of its folder");
        }
        let mut context = Item::new(Kind::Context, name, title.line);
        self.read_fields(&title, &mut context);
        context.questions = questions_of(&self.lines()[..title.end], 1);
        context.end = self.lines().len();
        self.items.push(context);
        let extra: Vec<usize> = self.doc.sections[1..].iter().filter(|section| !(section.level == 2 && section.title.eq_ignore_ascii_case("Contents"))).map(|section| section.line).collect();
        for line in extra {
            self.problem(line, "BR-15", "the README.md of a Context holds it and its `## Contents`; its ModelElements are files in `model/`");
        }
    }

    /// The `_index.md` of a folder of the design: its description, its fields, the bullets right after it, and its body up to its first
    /// `##`; a design system and a channel design say their class in `- type:` (BR-24), and an extension has none (ChannelDesign-BR-4).
    pub(super) fn design_index(&mut self, of: &DesignOf, name: &str) -> Option<Design> {
        let title = self.doc.sections.first().filter(|section| section.level == 1)?.clone();
        let (description, bullets, after) = md::item_head(self.lines(), &title);
        let mut fields: Vec<Field> = Vec::new();
        for bullet in bullets {
            let Some(caps) = FIELD_TEXT.captures(&bullet.text) else {
                self.problem(bullet.line, "BR-15", "a field of an index is written `- field: value`");
                continue;
            };
            let key = caps[1].to_string();
            if fields.iter().any(|field| field.key == key) {
                self.problem(bullet.line, "BR-15", format!("`{key}` is written twice"));
                continue;
            }
            let value = caps.get(2).map_or("", |value| value.as_str()).trim().to_string();
            fields.push(Field { key, value, line: bullet.line, children: bullet.children });
        }
        let typed = fields.iter().find(|field| field.key == "type").map(|field| field.line);
        match (of, typed) {
            (DesignOf::Extension, Some(line)) => {
                self.problem(line, "ChannelDesign-BR-4", "the extension of a channel has no `type` of its own: it is of the class of the design system it extends");
            }
            (DesignOf::System { .. }, None) => self.problem(1, "BR-24", "a design system says its class in `- type:`, after its description, e.g. `- type: HTMLDesignSystem`"),
            (DesignOf::Channel, None) => self.problem(1, "BR-24", "a channel design says its class in `- type:`, after its description, e.g. `- type: UIChannelDesign`"),
            _ => {}
        }
        let body = md::blocks(&self.lines()[after.min(title.end)..title.end]);
        Some(Design { of: of.clone(), name: name.to_string(), folder: String::new(), file: 0, description, fields, body })
    }

    pub(super) fn use_case(&mut self, context: Option<&str>) {
        let Some(title) = self.check_title() else { return };
        let (id, name) = self.split_title(&title);
        let mut use_case = Item::new(Kind::UseCase, id, title.line);
        use_case.name = name;
        use_case.container = context.map_or(Container::None, |name| Container::Context(name.to_string()));
        use_case.journey = context.is_none();
        self.read_fields(&title, &mut use_case);
        use_case.questions = questions_of(&self.lines()[..title.end], 1);
        use_case.end = title.end;
        if self.stem != use_case.id {
            self.problem(title.line, "BR-13", "a use case file is named by the ID of its use case");
        }
        self.items.push(use_case);
        let index = self.items.len() - 1;
        let mut in_requirements = false;
        for section in self.doc.sections[1..].iter().cloned() {
            if section.level == 2 && section.title == "Requirements" {
                in_requirements = true;
            } else if section.level == 2 {
                in_requirements = false;
                self.path(&section, index);
            } else if section.level == 3 && in_requirements {
                let requirement = self.make_item(&section, Kind::UCRequirement);
                self.items[requirement].parent = Some(index);
            } else {
                self.problem(section.line, "UseCase-BR-8", "a use case has `##` paths and `## Requirements` with `###` UCRequirements");
            }
        }
    }

    fn path(&mut self, section: &Section, use_case: usize) {
        let mut core = section.title.clone();
        let mut labels: Vec<String> = Vec::new();
        if let Some(trailing) = TRAILING_LINKS.captures(&section.title) {
            core = trailing[1].to_string();
            labels = md::labels(&trailing[2]).into_iter().map(str::to_string).collect();
        }
        let (label, condition) = if core == "main" {
            ("main".to_string(), None)
        } else if let Some(extension) = EXTENSION.captures(&core) {
            (extension[1].to_string(), Some(extension[2].to_string()))
        } else {
            self.problem(section.line, "Path-BR-1", "a path heading is `main`, or `<label>. <condition>`");
            return;
        };
        let use_case_id = self.items[use_case].id.clone();
        let mut path = Item::new(Kind::Path, format!("{use_case_id}-{label}"), section.line);
        path.name = condition;
        path.anchor = Some(section.anchor.clone());
        path.parent = Some(use_case);
        path.end = section.end;
        path.upstreams = labels.into_iter().map(|label| (label, section.line)).collect();
        path.questions = questions_of(&self.lines()[section.line - 1..section.end], section.line);
        path.label = label.clone();
        self.items.push(path);
        let path_index = self.items.len() - 1;

        let mut expected = 1;
        let mut current: Option<usize> = None;
        for index in section.start..section.end {
            let line = self.lines()[index].clone();
            if let Some(step) = STEP.captures(&line) {
                let number: usize = step[1].parse().unwrap_or(0);
                if number != expected {
                    self.problem(index + 1, "Path-BR-3", format!("the steps of a path are numbered from 1; expected {expected}"));
                }
                expected = number + 1;
                let step_label = if label == "main" { number.to_string() } else { format!("{label}{number}") };
                current = Some(self.step(index + 1, &step[2], path_index, use_case, step_label));
            } else if let (Some(step), Some(sub)) = (current, SUB_BULLET.captures(&line)) {
                if let Some(channels) = STEP_CHANNELS.captures(&sub[1]) {
                    self.channels(index + 1, channels.get(1).map_or("", |value| value.as_str()).trim(), step);
                } else {
                    self.outcomes(index + 1, &sub[1], step);
                }
            } else if FIELD_LINE.is_match(&line)
                && let Some(text) = FIELD_TEXT.captures(&line[2..])
            {
                let value = text.get(2).map_or("", |value| value.as_str()).trim().to_string();
                let field = Field { key: text[1].to_string(), value, line: index + 1, children: Vec::new() };
                let fields = &mut self.items[path_index].fields;
                match fields.iter_mut().find(|existing| existing.key == field.key) {
                    Some(existing) => *existing = field,
                    None => fields.push(field),
                }
            }
        }
    }

    fn step(&mut self, line: usize, text: &str, path: usize, use_case: usize, label: String) -> usize {
        let id = format!("{}-{label}", self.items[use_case].id);
        let mut step;
        if let Some(reference) = REFERENCE_STEP.captures(text) {
            step = Item::new(Kind::ReferenceStep, id, line);
            step.name = Some(reference[2].to_string());
            step.target = Some(reference[1].to_string());
            if TRAILING_LINKS.is_match(text) {
                self.problem(line, "ReferenceStep-BR-3", "a ReferenceStep has no upstreams");
            }
        } else {
            let mut body = text.to_string();
            let mut upstreams = Vec::new();
            if let Some(trailing) = TRAILING_LINKS.captures(text) {
                body = trailing[1].to_string();
                upstreams = md::labels(&trailing[2]).into_iter().map(|label| (label.to_string(), line)).collect();
            }
            step = Item::new(Kind::ActionStep, id, line);
            step.upstreams = upstreams;
            if let Some(actor) = ACTOR.captures(&body) {
                step.actor = Some(actor[1].to_string());
            } else if body.starts_with("System ") {
                step.actor = Some("System".to_string());
            } else {
                self.problem(line, "ActionStep-BR-2", "an ActionStep starts with its actor: a linked Actor, or `System`");
            }
            step.name = Some(body);
        }
        step.parent = Some(use_case);
        step.path = Some(path);
        step.label = label;
        self.items.push(step);
        self.items.len() - 1
    }

    /// The `- channels:` sub-bullet of an ActionStep: links to the channels it happens on, some of those of its use case.
    fn channels(&mut self, line: usize, value: &str, step: usize) {
        if self.items[step].kind != Kind::ActionStep {
            self.problem(line, "ActionStep-BR-12", "`- channels:` is a sub-bullet of an ActionStep; a use case that a step names has channels of its own");
        } else if !self.items[step].channels.is_empty() {
            self.problem(line, "ActionStep-BR-12", "a step has one `- channels:`");
        } else if !CHANNEL_LIST.is_match(value) {
            self.problem(line, "ActionStep-BR-12", "`- channels:` of a step is links to channels of its use case separated by commas, e.g. [`Kiosk`]");
        } else {
            let item = &mut self.items[step];
            item.channels = md::labels(value).into_iter().map(str::to_string).collect();
            item.end = line;
        }
    }

    /// The `- outcomes:` sub-bullet of an ActionStep: links to Entities, each with `new` or `deleted`, its fields, and its state in
    /// backticks, if any.
    fn outcomes(&mut self, line: usize, text: &str, step: usize) {
        let Some(caps) = OUTCOMES.captures(text).filter(|_| self.items[step].kind == Kind::ActionStep) else {
            self.problem(line, "Outcome-BR-1", "the sub-bullets of a step are `- outcomes:` and `- channels:`, under an ActionStep");
            return;
        };
        if !self.items[step].outcomes.is_empty() {
            self.problem(line, "Outcome-BR-1", "a step has one `- outcomes:`");
            return;
        }
        let value = caps.get(1).map_or("", |value| value.as_str()).trim().to_string();
        if !OUTCOME_LIST.is_match(&value) {
            self.problem(
                line,
                "Outcome-BR-1",
                "`- outcomes:` is links to Entities separated by commas, each with `new` or `deleted` before it when it creates or deletes, its field after a dot, or two or more in parentheses after a dot, and its state in backticks, if any",
            );
            return;
        }
        let item = &mut self.items[step];
        item.outcomes = OUTCOME
            .captures_iter(&value)
            .map(|outcome| {
                let fields = match (outcome.get(3), outcome.get(4)) {
                    (Some(field), _) => vec![field.as_str().to_string()],
                    (None, Some(fields)) => fields.as_str().split(", ").map(str::to_string).collect(),
                    (None, None) => Vec::new(),
                };
                Outcome {
                    entity: format!("`{}`", &outcome[2]),
                    state: outcome.get(5).map(|state| state.as_str().to_string()),
                    line,
                    fields,
                    change: outcome.get(1).map(|change| change.as_str().to_string()),
                }
            })
            .collect();
        item.end = line;
    }
}
