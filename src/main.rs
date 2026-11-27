// No console window for the release build on Windows.
#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod spec;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::OnceLock;

use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;

const CSS: &str = include_str!("style.css");

/// The folder of the specification, set once before the window opens.
static ROOT: OnceLock<PathBuf> = OnceLock::new();

const HELP: &str = "\
Usage: uspecsui [--list] [<folder>]

Opens the folder of a specification, the current one by default, and lists its Markdown files by folder.

  --list        print the list, with no window
  --version     print the version
  --help        print this help";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (list, path) = match args.first().and_then(|a| a.to_str()) {
        Some("--version" | "-V") => {
            println!("uspecsui {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--help" | "-h") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("--list") => (true, args.get(1)),
        _ => (false, args.first()),
    };

    let root = path.map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let root = match std::path::absolute(&root) {
        Ok(root) if root.is_dir() => root,
        _ => {
            eprintln!("uspecsui: not a folder: {}", root.display());
            return ExitCode::FAILURE;
        }
    };

    if list {
        return match spec::read(&root) {
            Ok(spec) => {
                print_list(&spec);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("uspecsui: {}: {e}", root.display());
                ExitCode::FAILURE
            }
        };
    }

    let title = format!("uspecsui -- {}", root.display());
    ROOT.set(root).expect("ROOT is set once");

    // WebView2 writes its data here, not next to the app, whose folder npm may install where it cannot write.
    let data_dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("uspecsui");

    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(1000.0, 760.0));
    let config = Config::new()
        .with_window(window)
        .with_data_directory(data_dir)
        .with_menu(None);
    dioxus::LaunchBuilder::desktop().with_cfg(config).launch(App);
    ExitCode::SUCCESS
}

fn print_list(spec: &spec::Spec) {
    for folder in &spec.folders {
        println!("{}", if folder.path.is_empty() { "." } else { &folder.path });
        for file in &folder.files {
            match &file.title {
                Some(title) => println!("  {}  {title}", file.name),
                None => println!("  {}", file.name),
            }
        }
    }
    println!("{} Markdown files in {} folders", spec.file_count(), spec.folders.len());
}

#[component]
fn App() -> Element {
    // The folder is read off the UI thread, so the window shows at once.
    let spec = use_resource(|| async {
        let root = ROOT.get().cloned().expect("ROOT is set before launch");
        tokio::task::spawn_blocking(move || spec::read(&root)).await
    });

    rsx! {
        style { {CSS} }
        match &*spec.read() {
            None => rsx! { p { class: "status", "Reading..." } },
            Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
            Some(Ok(Err(e))) => rsx! { p { class: "error", "{e}" } },
            Some(Ok(Ok(spec))) => spec_view(spec),
        }
    }
}

fn spec_view(spec: &spec::Spec) -> Element {
    let files = spec.file_count();
    let folders = spec.folders.len();
    let root = spec.root.display().to_string();
    rsx! {
        header {
            h1 { "{root}" }
            p { class: "status", "{files} Markdown files in {folders} folders" }
        }
        if spec.folders.is_empty() {
            p { class: "status", "No Markdown files here." }
        }
        for folder in spec.folders.iter() {
            section { key: "{folder.path}",
                h2 { if folder.path.is_empty() { "." } else { "{folder.path}" } }
                ul {
                    for file in folder.files.iter() {
                        li { key: "{file.name}",
                            span { class: "name", "{file.name}" }
                            if let Some(title) = &file.title {
                                span { class: "title", "{title}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
