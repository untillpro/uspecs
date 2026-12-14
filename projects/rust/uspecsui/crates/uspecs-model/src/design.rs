//! The folders of the design, which are no items: the design systems, the channel designs, and the extensions of their design systems,
//! each with what its `_index.md` says, and how the model finds them.

use crate::md::Block;
use crate::model::{Field, Model};

/// What a folder of the design is, by its `_index.md`: a design system, of the product or of the Library that it takes, the design of a
/// channel, or the extension of the design system of a channel, its `ds/`.
#[derive(Clone, Debug, PartialEq)]
pub enum DesignOf {
    System { library: bool },
    Channel,
    Extension,
}

/// A folder of the design, which is no item: what it is; its name, the name of a design system, or the ID of the channel of a channel
/// design or of an extension; the path of its folder from the root, `..` up to the Library for one of the Library; the index of its
/// `_index.md` in `Model::files`; and what its `_index.md` says: its description, its fields, e.g. `type`, `ds`, `start`, `themes`,
/// `layouts`, and `frame`, and its body after them, such as the foundations of a design system.
#[derive(Clone, Debug)]
pub struct Design {
    pub of: DesignOf,
    pub name: String,
    pub folder: String,
    pub file: usize,
    pub description: String,
    pub fields: Vec<Field>,
    pub body: Vec<Block>,
}

impl Design {
    pub fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.key == key)
    }

    /// The names a field lists, separated by commas, e.g. `themes: light, dark`, each its first word, a layout without the size of its screen.
    pub fn names(&self, key: &str) -> Vec<String> {
        self.field(key).map_or_else(Vec::new, |field| field.value.split(',').filter_map(|entry| entry.split_whitespace().next()).map(str::to_string).collect())
    }

    /// The layouts of a design system, `- layouts:`, in its order, each with the size of its screen when it gives one, e.g.
    /// `phone 390x844, tablet`.
    pub fn layouts(&self) -> Vec<Layout> {
        self.field("layouts").map_or_else(Vec::new, |field| field.value.split(',').filter_map(Layout::parse).collect())
    }
}

/// A layout of a design system: its name, the context of the tokens and the value of `data-layout`, and the size of its screen in CSS
/// pixels, its width and its height, when it gives one, at which a drawing in that layout is drawn inside the outline of a device.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub name: String,
    pub size: Option<(u32, u32)>,
}

impl Layout {
    /// A layout as `- layouts:` lists it, its name and, after it, the size of its screen, if any, `<width>x<height>`, e.g. `phone 390x844`;
    /// none for an empty entry. A malformed size, one of zero, or more words is none, as `uspecs.py` reports it (UIDesignSystem-BR-2).
    pub fn parse(entry: &str) -> Option<Layout> {
        let mut words = entry.split_whitespace();
        let name = words.next()?.to_string();
        let size = match (words.next(), words.next()) {
            (Some(size), None) => size.split_once('x').and_then(|(width, height)| {
                let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
                if !digits(width) || !digits(height) {
                    return None;
                }
                Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?)).filter(|&(width, height)| width > 0 && height > 0)
            }),
            _ => None,
        };
        Some(Layout { name, size })
    }
}

impl Model {
    /// The folder of the design at a path, e.g. `design/ds/web` or `design/channels/TableQR`.
    pub fn design_at(&self, folder: &str) -> Option<&Design> {
        self.designs.iter().find(|design| design.folder == folder)
    }

    /// A design system of the product, its own or one of the Library that it takes, by its name.
    pub fn design_system(&self, name: &str) -> Option<&Design> {
        self.designs.iter().find(|design| matches!(design.of, DesignOf::System { .. }) && design.name == name)
    }

    /// The design of a channel, by the ID of the channel.
    pub fn channel_design(&self, channel: &str) -> Option<&Design> {
        self.designs.iter().find(|design| design.of == DesignOf::Channel && design.name == channel)
    }

    /// The extension of the design system of a channel, its `ds/`, by the ID of the channel.
    pub fn extension(&self, channel: &str) -> Option<&Design> {
        self.designs.iter().find(|design| design.of == DesignOf::Extension && design.name == channel)
    }

    /// The design system that a channel draws with, `- ds:` of its channel design.
    pub fn system_of(&self, channel: &str) -> Option<&Design> {
        let named = self.channel_design(channel)?.field("ds")?.value.trim().to_string();
        self.design_system(&named)
    }

    /// The themes that the drawings of a channel offer, of those of the design system it draws with: those that its channel design names,
    /// `- themes:`, in its order, each once, or, with none of them, all of them (UIChannelDesign-BR-2); the first is the one they open in.
    pub fn themes_of(&self, channel: &str) -> Vec<String> {
        let all = self.system_of(channel).map_or_else(Vec::new, |system| system.names("themes"));
        let own = self.channel_design(channel).map_or_else(Vec::new, |design| design.names("themes"));
        if own.is_empty() {
            return all;
        }
        let mut kept: Vec<String> = Vec::new();
        for name in own {
            if all.contains(&name) && !kept.contains(&name) {
                kept.push(name);
            }
        }
        if kept.is_empty() { all } else { kept }
    }

    /// The layouts that the drawings of a channel offer, each with the size of its screen from the design system it draws with: those that its
    /// channel design names, `- layouts:`, in its order, each once, or, with none of them, all of them (UIChannelDesign-BR-2); the first is the one
    /// they open in.
    pub fn layouts_of(&self, channel: &str) -> Vec<Layout> {
        let all = self.system_of(channel).map_or_else(Vec::new, Design::layouts);
        let own = self.channel_design(channel).map_or_else(Vec::new, |design| design.names("layouts"));
        if own.is_empty() {
            return all;
        }
        let mut kept: Vec<Layout> = Vec::new();
        for name in own {
            if let Some(layout) = all.iter().find(|layout| layout.name == name).filter(|layout| !kept.contains(layout)) {
                kept.push(layout.clone());
            }
        }
        if kept.is_empty() { all } else { kept }
    }

    /// The frame of a UI channel, `- frame:` of the extension of its design system, or else of the design system.
    pub fn frame_of(&self, channel: &str) -> Option<(&Design, &Field)> {
        let own = self.extension(channel).and_then(|extension| extension.field("frame").map(|frame| (extension, frame)));
        own.or_else(|| self.system_of(channel).and_then(|system| system.field("frame").map(|frame| (system, frame))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(name: &str, size: Option<(u32, u32)>) -> Option<Layout> {
        Some(Layout { name: name.to_string(), size })
    }

    #[test]
    fn layouts() {
        assert_eq!(Layout::parse(" phone 390x844 "), layout("phone", Some((390, 844))));
        assert_eq!(Layout::parse("tablet"), layout("tablet", None));
        assert_eq!(Layout::parse("  "), None);
        // A malformed size, one of zero, or more words: the name alone, as uspecs.py reports the entry
        for entry in ["phone 390", "phone 390x", "phone x844", "phone 390X844", "phone +390x844", "phone 0x844", "phone 390x0", "phone 390 x 844", "phone 390x844 tall"] {
            assert_eq!(Layout::parse(entry), layout("phone", None), "{entry}");
        }
        let system = Design {
            of: DesignOf::System { library: false },
            name: "web".to_string(),
            folder: "design/ds/web".to_string(),
            file: 0,
            description: String::new(),
            fields: vec![Field { key: "layouts".to_string(), value: "phone 390x844, tablet 820x1180, desk".to_string(), line: 1, children: Vec::new() }],
            body: Vec::new(),
        };
        assert_eq!(system.names("layouts"), ["phone", "tablet", "desk"]);
        assert_eq!(system.layouts().iter().map(|layout| layout.size).collect::<Vec<_>>(), [Some((390, 844)), Some((820, 1180)), None]);
    }
}
