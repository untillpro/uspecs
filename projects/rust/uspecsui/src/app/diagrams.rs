//! The diagrams of the pages: a fenced block of `mermaid`, in the body of an item or in the Markdown of a page of the workspace, such as
//! `## Flows` of a project, is a container with its source, which a script of the page draws as its diagram, in the colours of the look
//! and the appearance, and draws again when its source or the look or the appearance changes; a block that Mermaid cannot read shows
//! its source as code, with why under it.
//!
//! Mermaid is vendored, `src/vendor/mermaid/mermaid.min.js`, its LICENSE, MIT, beside it: version 11.17.2 of the npm package `mermaid`,
//! its `dist/mermaid.min.js`, the package of integrity
//! `sha512-V6K3C8EBdEsPFZXSKMJe6ppQOENxuHARr9GvHX4hh47lAbhMRD9qf4oEK7LoaRQxULMa80/qt5gHO73aCleBBg==`. It is in the binary, nothing is
//! fetched, and the page loads it once, when it first shows a diagram, so that a start with none is not slowed by it.

use super::*;

/// Mermaid, as its release ships it.
const MERMAID: &str = include_str!("../vendor/mermaid/mermaid.min.js");

/// Whether a fenced block is a diagram: its info string `mermaid`, whatever follows it.
pub(super) fn is_diagram(info: &str) -> bool {
    info.split_whitespace().next() == Some("mermaid")
}

/// The container of a diagram, its source in an attribute, which the script draws into; the nodes it draws are the script's alone, as
/// nothing of it is drawn here.
pub(super) fn diagram_view(position: usize, source: &str) -> Element {
    rsx! {
        div { key: "{position}", class: "sh-diagram", "data-source": "{source}" }
    }
}

/// The path that the page loads Mermaid from, which the app serves from its binary.
const MERMAID_PATH: &str = "uspecsui-mermaid";

/// Installs the script of the diagrams once, and serves Mermaid to the page, which loads it the first time that it shows a diagram; a
/// script too large for an eval, so the page loads it as a file, at its top, as its last line sets `globalThis.mermaid`.
pub(super) fn use_diagrams() {
    dioxus::desktop::use_asset_handler(MERMAID_PATH, |_, responder| {
        let response = dioxus::desktop::wry::http::Response::builder()
            .header("Content-Type", "text/javascript; charset=utf-8")
            .body(MERMAID.as_bytes())
            .unwrap_or_default();
        responder.respond(response);
    });
    use_hook(|| {
        spawn(async move {
            let mut messages = document::eval(&format!(
                r#"
                window.shDiagramsSend = (message) => dioxus.send(message);
                window.shDiagramsSource = '/{MERMAID_PATH}/mermaid.min.js';
                {DIAGRAMS_SCRIPT}
                await new Promise(() => {{}});
                "#
            ));
            while let Ok(message) = messages.recv::<String>().await {
                match message.strip_prefix("loaded:") {
                    Some(took) => tracing::info!("loaded Mermaid in {took} ms"),
                    None => tracing::error!("{message}"),
                }
            }
        });
    });
}

/// The script of the diagrams: it watches the page for containers of diagrams, asks for Mermaid the first time it finds one, and draws
/// each whose source, or the look of the page, light or dark, changed since it drew it, in the themes of Mermaid, as GitHub draws them; a diagram that cannot be drawn shows its source and why.
const DIAGRAMS_SCRIPT: &str = r#"(function () {
  if (window.shDiagrams) return;
  var asked = false, running = false, again = false, timer = null, count = 0;

  // The look of the page for Mermaid: its own themes, as GitHub draws them, `default` in a light look and `dark` in a dark one, in the
  // face of the page
  function palette() {
    var style = getComputedStyle(document.documentElement);
    var dark = style.colorScheme === 'dark';
    return { dark: dark, font: style.getPropertyValue('--font-sans').trim() };
  }

  function sourceOf(element) { return element.getAttribute('data-source') || ''; }

  // A short reason: the first line of the error of Mermaid, and its last, which says what it expected
  function reason(error) {
    var lines = String((error && error.message) || error || 'unknown error').split('\n')
      .map(function (line) { return line.trim(); })
      .filter(function (line) { return line && !/^-*\^$/.test(line); });
    if (lines.length < 2) return lines[0] || 'unknown error';
    return lines[0] + ' ' + lines[lines.length - 1];
  }

  function failed(element, source, error) {
    var code = document.createElement('pre');
    code.className = 'sh-code';
    code.textContent = source;
    var note = document.createElement('p');
    note.className = 'sh-diagram-note';
    note.textContent = 'The diagram could not be drawn: ' + reason(error);
    element.replaceChildren(code, note);
    element.dataset.state = 'failed';
  }

  async function draw() {
    if (running) { again = true; return; }
    if (!document.querySelector('.sh-diagram')) return;
    if (!window.mermaid) {
      if (!asked) {
        asked = true;
        var started = performance.now();
        var tag = document.createElement('script');
        tag.src = window.shDiagramsSource;
        tag.onload = function () { window.shDiagramsSend('loaded:' + Math.round(performance.now() - started)); draw(); };
        tag.onerror = function () { window.shDiagramsSend('Mermaid did not load from ' + tag.src); };
        document.head.appendChild(tag);
      }
      return;
    }
    running = true;
    try {
      do {
        again = false;
        var colours = palette();
        var signature = JSON.stringify(colours);
        var stale = Array.prototype.filter.call(document.querySelectorAll('.sh-diagram'), function (element) {
          return element.shDrawn !== signature + '\n' + sourceOf(element);
        });
        if (!stale.length) break;
        window.mermaid.initialize({
          startOnLoad: false,
          securityLevel: 'strict',
          suppressErrorRendering: true,
          theme: colours.dark ? 'dark' : 'default',
          darkMode: colours.dark,
          fontFamily: colours.font,
          themeVariables: { fontFamily: colours.font },
          flowchart: { curve: 'basis', htmlLabels: true }
        });
        for (var at = 0; at < stale.length; at++) {
          var element = stale[at];
          if (!element.isConnected) continue;
          var source = sourceOf(element);
          var id = 'sh-diagram-' + (++count);
          try {
            var result = await window.mermaid.render(id, source);
            if (sourceOf(element) !== source) { again = true; continue; }
            element.innerHTML = result.svg;
            element.dataset.state = 'drawn';
          } catch (error) {
            // What Mermaid left in the page as it drew
            ['d' + id, id].forEach(function (left) { var node = document.getElementById(left); if (node) node.remove(); });
            failed(element, source, error);
          }
          element.shDrawn = signature + '\n' + source;
        }
      } while (again);
    } finally {
      running = false;
    }
  }

  function later() {
    if (timer) return;
    timer = setTimeout(function () { timer = null; draw(); }, 30);
  }

  new MutationObserver(later).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['data-source'] });
  new MutationObserver(later).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-look'] });
  window.matchMedia('(prefers-color-scheme: light)').addEventListener('change', later);
  window.shDiagrams = { draw: draw };
  later();
})();
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagram_blocks() {
        assert!(is_diagram("mermaid"));
        assert!(is_diagram(" mermaid title"));
        assert!(!is_diagram("json"));
        assert!(!is_diagram(""));
        assert!(MERMAID.contains("globalThis[\"mermaid\"]"));
    }
}
