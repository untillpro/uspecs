//! Inspect, in every window and in every build: Shift and a right click shows the menu of the webview, and F12 opens the developer tools.

use dioxus::desktop::{Config, WindowBuilder};
use dioxus::prelude::*;

/// Leaves a right click with Shift to the menu of the webview, before any menu of uspecsui hears of it, as a browser does; any other
/// shows no menu but those of uspecsui. By the mouse, or by Ctrl and a click on a Mac: Shift and F10, the keys of the menu, are not it.
/// On a Mac, the press of that click goes no further either, as the menu takes its release, and a drag that it started would never end.
/// It tells the window of F12, which `use_f12` hears. A frame hears its own clicks and keys alone, so every page that the app draws in
/// one has it too.
pub const INSPECT: &str = "<script>
window.addEventListener('contextmenu', function (event) {
  if (event.shiftKey && (event.button === 2 || event.ctrlKey)) event.stopPropagation();
  else event.preventDefault();
}, true);
window.addEventListener('mousedown', function (event) {
  if (event.shiftKey && event.ctrlKey && event.button === 0 && /Mac/.test(navigator.platform)) event.stopPropagation();
}, true);
window.addEventListener('keydown', function (event) {
  if (event.key === 'F12' && event.isTrusted && !event.repeat) window.top.postMessage({ uspecsuiF12: true }, '*');
}, true);
</script>";

/// What every window of the app has: the data of its webview in the profile, no menu bar, and `INSPECT`. Dioxus turns the menu of the
/// webview off in a release, and the developer tools with it, so it is left on in every build.
pub fn window_config(window: WindowBuilder) -> Config {
    Config::new()
        .with_window(window)
        .with_data_directory(crate::profile::webview_dir())
        .with_menu(None)
        .with_disable_context_menu(false)
        .with_custom_head(INSPECT.to_string())
}

/// Opens the developer tools of its window on F12: the webview of a Mac has no such key, and Dioxus turns those of WebView2 off.
pub fn use_f12() {
    use_hook(|| {
        spawn(async move {
            let mut presses = document::eval(
                "window.addEventListener('message', (event) => { if (event.data && event.data.uspecsuiF12) dioxus.send(true); }); await new Promise(() => {});",
            );
            while presses.recv::<bool>().await.is_ok() {
                dioxus::desktop::window().webview.open_devtools();
            }
        });
    });
}
