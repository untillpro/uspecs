// No console window for the release build on Windows.
#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod anatomy;
mod app;
mod hub;
mod icons;
mod log;
mod profile;
mod remote;
mod search;
mod settings;
mod state;
mod update;
mod watch;
mod workspace;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::OnceLock;

use dioxus::desktop::tao::dpi::{PhysicalPosition, PhysicalSize};
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use uspecs_model::{Loader, Model};

const HELP: &str = "\
Usage: uspecsui [--list] [--open <id>] [--verbose] [<folder>]

Opens a SpecsHub specification, the current folder by default: its model, by context and by type, and the page of each item, with
what it links and what links it. A folder of products, or a folder with products/ or specs/products/ that holds them, as a specifications hub has
them, opens its products, one at a time, which the heading Products of the tree switches. The window follows the files as they change.

  --list        print the items of each product by kind, and its problems, with no window
  --open <id>   open the page of an item, by its product and its qualified ID, e.g. shop:UC-3 or shop:payment/Payment, or
                of a folder, a group, or a Feature, by its product and its path, e.g. shop:actors/guests or shop:normative/pos,
                or of the glossary, e.g. shop:glossary; with no product, the first; in a hub, by the name of the hub too,
                e.g. shop/ordering:UC-3, as the counters of the IDs name it; in a hub, a page of it by its place,
                e.g. library/code-rules/python#CR-2, deliverable/uspecsui, project/uspecsui/architecture
  --profile <folder>
                keep the settings, the state, the log, and the data of the webview in the folder, made when missing, and leave those
                of other runs as they are, to develop or to test; the title of the window names it
  --verbose     write the debug lines to the log too, as USPECSUI_LOG=debug does; the log is a file a day in
                ~/.local/state/uspecsui/logs, or $XDG_STATE_HOME/uspecsui/logs, the last 7 kept
  --version     print the version
  --help        print this help";

/// The folder of the products, a product itself or a folder of them, set once before the window opens.
pub static ROOT: OnceLock<PathBuf> = OnceLock::new();
/// The qualified ID of the item whose page the window opens with, if any.
pub static OPEN: OnceLock<String> = OnceLock::new();
/// What the last run saved, read once before the window opens.
pub static SAVED: OnceLock<state::Saved> = OnceLock::new();
/// The repo of the specification and its path in it, the key of its status between runs; none outside a repo with an `origin`.
pub static REPO: OnceLock<Option<(String, String)>> = OnceLock::new();
/// The settings, read once before the window opens.
pub static SETTINGS: OnceLock<settings::Settings> = OnceLock::new();
/// The size of the window on a first run, in logical pixels.
pub const WINDOW_SIZE: (f64, f64) = (1280.0, 820.0);

fn main() -> ExitCode {
    let mut list = false;
    let mut verbose = std::env::var("USPECSUI_LOG").is_ok_and(|level| level.eq_ignore_ascii_case("debug"));
    let mut open = None;
    let mut profile = None;
    let mut path = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--version" | "-V") => {
                attach_terminal();
                println!("uspecsui {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            Some("--help" | "-h") => {
                attach_terminal();
                println!("{HELP}");
                return ExitCode::SUCCESS;
            }
            Some("--list") => list = true,
            Some("--verbose") => verbose = true,
            Some("--open") => open = args.next().map(|id| id.to_string_lossy().into_owned()),
            Some("--profile") => match args.next().filter(|folder| !folder.to_string_lossy().starts_with("--")) {
                Some(folder) => profile = Some(PathBuf::from(folder)),
                None => return fail("--profile needs a folder"),
            },
            _ => path = Some(arg),
        }
    }

    let root = path.map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let root = match std::path::absolute(&root) {
        Ok(root) if root.is_dir() => root,
        _ => return fail(&format!("not a folder: {}", root.display())),
    };

    // The folder of the products: the folder opened, or its `products/`, as a repository of specifications has them, or its `specs/products/`
    let root = hub::home(&root);

    // `--open` by the hub too: `<hub>/<product>:<id>`, the hub the one opened
    let open = match open.map(|open| workspace::unhub(&open, workspace::root_of(&root).and_then(|hub| workspace::config_of(&hub)).and_then(|config| config.name).as_deref())) {
        Some(Err(error)) => return fail(&error.to_string()),
        open => open.and_then(Result::ok),
    };

    if list {
        attach_terminal();
        let products = hub::products(&root);
        if products.is_empty() {
            println!("no product in {}", root.display());
        }
        for folder in &products {
            if products.len() > 1 {
                println!("== {}", folder.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned()));
            }
            print_list(&Loader::new(folder).load());
        }
        return ExitCode::SUCCESS;
    }

    // Before the log, the first that is written
    if let Some(Err(error)) = profile.map(|folder| profile::set(&folder)) {
        return fail(&error);
    }

    // The log, for the window only: what prints writes nothing to it; its first line names the run, its folder, and its repo
    log::init(verbose);
    let repo = state::repo_of(&root);
    let named = repo.as_ref().map_or_else(|| "no repo".to_string(), |(repo, path)| if path.is_empty() { repo.clone() } else { format!("{repo}, {path}") });
    tracing::info!("uspecsui {}, {}, {named}", env!("CARGO_PKG_VERSION"), root.display());

    let title = format!("{} -- {}", profile::app_name(), root.display());
    REPO.set(repo).expect("REPO is set once");
    ROOT.set(root).expect("ROOT is set once");
    if let Some(open) = open {
        OPEN.set(open).expect("OPEN is set once");
    }

    let mut window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(WINDOW_SIZE.0, WINDOW_SIZE.1));
    // Where the last run left it; the app moves it back on a monitor, and maximizes it, before it shows
    let saved = state::load();
    if let Some(bounds) = saved.window {
        window = window
            .with_position(PhysicalPosition::new(bounds.x, bounds.y))
            .with_inner_size(PhysicalSize::new(bounds.width, bounds.height));
    }
    SAVED.set(saved).expect("SAVED is set once");
    // The look and the appearance are on <html> and the stylesheets in its head from the first paint, so that the window never shows
    // another look while it loads
    let settings = settings::load();
    SETTINGS.set(settings).expect("SETTINGS is set once");
    let config = Config::new()
        .with_window(window)
        .with_data_directory(profile::webview_dir())
        .with_custom_index(index(settings))
        .with_menu(None);
    // A debug build, which no `dx` bundles, has no icon of its own embedded, and Dioxus would draw its own; the release takes the .ico
    // that `dx build` embeds. The tile, as Windows draws the window icon in the task bar, where an icon fills its place; macOS draws no
    // window icon
    #[cfg(debug_assertions)]
    let config = match dioxus::desktop::icon_from_memory(include_bytes!("../icons/icon-tile.png")) {
        Ok(icon) => config.with_icon(icon),
        Err(error) => {
            tracing::warn!("the icon of the window was not read: {error}");
            config
        }
    };
    dioxus::LaunchBuilder::desktop().with_cfg(config).launch(app::App);
    ExitCode::SUCCESS
}

/// Tells an error in the terminal that the app was started from, and ends the run.
fn fail(error: &str) -> ExitCode {
    attach_terminal();
    eprintln!("uspecsui: {error}");
    ExitCode::FAILURE
}

/// The page of a window of the app before anything is drawn in it: the look and the appearance on its <html>, and the stylesheets in its head.
pub fn index(settings: settings::Settings) -> String {
    format!(
        "<!DOCTYPE html>\n<html{}>\n<head>\n<title>uspecsui</title>\n<meta charset=\"utf-8\">\n<style>{}</style>\n<style>{}</style>\n</head>\n<body>\n<div id=\"main\"></div>\n</body>\n</html>\n",
        settings.html_attributes(),
        app::TOKENS,
        app::CSS
    )
}

/// Attaches the app to the terminal it was started from, so that what it prints shows there: the release build is a Windows GUI
/// program, which Windows attaches to no terminal. Only when it prints; the window stays free of the terminal, so that closing the
/// terminal does not close it.
#[cfg(windows)]
fn attach_terminal() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    // SAFETY: AttachConsole takes a process ID and touches no memory of ours; with no terminal to attach to, it fails, and the app
    // prints where it would have printed anyway
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
fn attach_terminal() {}

fn print_list(model: &Model) {
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for item in &model.items {
        *kinds.entry(item.kind.name()).or_default() += 1;
    }
    for (kind, count) in &kinds {
        println!("{kind:<24}{count:>6}");
    }
    for problem in &model.problems {
        println!("problem: {}:{}: {}: {}", problem.file, problem.line, problem.rule, problem.message);
    }
    println!(
        "{} items, {} links, {} problems, {} open questions; {} files read in {:.0} ms",
        model.items.len(),
        model.links.len(),
        model.problems.len(),
        model.open_questions(),
        model.stats.files,
        model.stats.millis
    );
}
