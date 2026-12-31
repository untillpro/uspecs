//! The version of the format that the parser reads, `SPECSHUB`, taken from the frontmatter of the skill that writes it, so that it is written once.

use std::path::Path;

const SKILL: &str = "../../../../../.claude/skills/uspecs-specshub/SKILL.md";

fn main() {
    let skill = Path::new(env!("CARGO_MANIFEST_DIR")).join(SKILL);
    println!("cargo:rerun-if-changed={}", skill.display());
    let text = std::fs::read_to_string(&skill).unwrap_or_else(|error| panic!("{}: {error}", skill.display()));
    let front = text.lines().skip(1).take_while(|line| line.trim_end() != "---");
    let version = front.filter_map(|line| line.trim().strip_prefix("specshub:")).map(|version| version.trim().trim_matches('"')).next();
    let version = version.filter(|version| version.split('.').count() == 2 && version.split('.').all(|part| part.parse::<u32>().is_ok()));
    println!("cargo:rustc-env=SPECSHUB={}", version.unwrap_or_else(|| panic!("{}: no `specshub: \"<major>.<minor>\"` in its frontmatter", skill.display())));
}
