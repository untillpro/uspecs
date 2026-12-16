//! The diagrams of the pages: a fenced block of `mermaid`, in the body of an item or in the Markdown of a page of the specifications hub, such as
//! `## Flows` of a project, is a container with its source, which a script of the page draws as its diagram, in the colours of the look
//! and the appearance, and draws again when its source or the look or the appearance changes; a block that Mermaid cannot read shows
//! its source as code, with why under it. A diagram drawn is zoomed and moved in its place, `zoom.rs`, and has its tools at its top right on a
//! hover: Zoom out, Zoom in, and Fit; Expand, which opens it over the window, fit to it; and Copy, which copies its source.
//!
//! Mermaid is vendored, `src/vendor/mermaid/mermaid.min.js`, its LICENSE, MIT, beside it: version 11.17.2 of the npm package `mermaid`,
//! its `dist/mermaid.min.js`, the package of integrity
//! `sha512-V6K3C8EBdEsPFZXSKMJe6ppQOENxuHARr9GvHX4hh47lAbhMRD9qf4oEK7LoaRQxULMa80/qt5gHO73aCleBBg==`. It is in the binary, nothing is
//! fetched, and a page loads it once, when it first shows a diagram, so that a start with none is not slowed by it; the ER diagram of a model,
//! `er.rs`, is drawn by it too, each in its turn.

use super::*;

/// Mermaid, as its release ships it.
const MERMAID: &str = include_str!("../vendor/mermaid/mermaid.min.js");

/// Whether a fenced block is a diagram: its info string `mermaid`, whatever follows it.
pub(super) fn is_diagram(info: &str) -> bool {
    info.split_whitespace().next() == Some("mermaid")
}

/// The keys of the pages of the specifications hub that the nodes of a diagram open, by the names of the nodes.
pub(super) type NodePages = std::collections::BTreeMap<String, String>;

/// The container of a diagram, its source in an attribute, which the script draws into, and the pages that its nodes open in another; the
/// nodes it draws are the script's alone, as nothing of it is drawn here.
pub(super) fn diagram_view(position: usize, source: &str, nodes: Option<&NodePages>) -> Element {
    let opens = nodes.map(|nodes| opened_by(source, nodes)).filter(|opens| !opens.is_empty()).map(|opens| serde_json::to_string(&opens).unwrap_or_default());
    rsx! {
        div { key: "{position}", class: "sh-diagram", "data-source": "{source}", "data-opens": opens }
    }
}

/// The pages that the nodes of a source may open, those whose names it has; the script leaves out the actors and the technology nodes,
/// which may have the name of a part and are none.
fn opened_by(source: &str, nodes: &NodePages) -> NodePages {
    nodes.iter().filter(|(name, _)| source.contains(name.as_str())).map(|(name, key)| (name.clone(), key.clone())).collect()
}

/// A message of a script of the diagrams, a click on a node that opens a page, `page:0:<key>`, or `page:1:<key>` with Ctrl, as its key and
/// whether it opens in a regular tab; none for any other.
pub(super) fn page_asked(message: &str) -> Option<(String, bool)> {
    let (ctrl, key) = message.strip_prefix("page:")?.split_once(':')?;
    Some((key.to_string(), ctrl == "1"))
}

/// The path that the page loads Mermaid from, which the app serves from its binary, as the script of it names it.
const MERMAID_PATH: &str = "uspecsui-mermaid";

/// Serves Mermaid to the page of a window, which loads it the first time that it shows a diagram; a script too large for an eval, so the
/// page loads it as a file, at its top, as its last line sets `globalThis.mermaid`.
pub(super) fn serve_mermaid() {
    dioxus::desktop::use_asset_handler(MERMAID_PATH, |_, responder| {
        let response = dioxus::desktop::wry::http::Response::builder()
            .header("Content-Type", "text/javascript; charset=utf-8")
            .body(MERMAID.as_bytes())
            .unwrap_or_default();
        responder.respond(response);
    });
}

/// What a page says of Mermaid, which the log keeps: how long it took to load, or why something was not drawn.
pub(super) fn log_mermaid(message: &str) {
    match message.strip_prefix("loaded:") {
        Some(took) => tracing::info!("loaded Mermaid in {took} ms"),
        None => tracing::error!("{message}"),
    }
}

/// Installs the script of the diagrams once, serves Mermaid to the page, and opens the pages of the nodes clicked.
pub(super) fn use_diagrams(state: State) {
    serve_mermaid();
    use_hook(move || {
        spawn(async move {
            let mut messages = document::eval(&format!(
                r#"
                window.shMermaidSend = (message) => dioxus.send(message);
                window.shDiagramSend = window.shMermaidSend;
                {ZOOM_SCRIPT}
                {MERMAID_SCRIPT}
                {DIAGRAMS_SCRIPT}
                await new Promise(() => {{}});
                "#
            ));
            while let Ok(message) = messages.recv::<String>().await {
                match page_asked(&message) {
                    Some((key, regular)) => state.open_as(Page::Hub(key), 0.0, if regular { Opening::Regular } else { Opening::Preview }),
                    None => log_mermaid(&message),
                }
            }
        });
    });
}

/// Mermaid in a page, for every script that draws with it: loaded the first time that one asks, and one diagram drawn at a time, in its
/// turn, as the configuration of Mermaid is one for the page; `window.shMermaidSend` tells the app how it went.
pub(super) const MERMAID_SCRIPT: &str = r#"window.shMermaid = window.shMermaid || (function () {
  var loading = null, last = Promise.resolve(), count = 0;

  function load() {
    return loading || (loading = new Promise(function (done, failed) {
      var started = performance.now();
      var tag = document.createElement('script');
      tag.src = '/uspecsui-mermaid/mermaid.min.js';
      tag.onload = function () { window.shMermaidSend('loaded:' + Math.round(performance.now() - started)); done(); };
      tag.onerror = function () { window.shMermaidSend('Mermaid did not load from ' + tag.src); failed(new Error('Mermaid did not load')); };
      document.head.appendChild(tag);
    }));
  }

  // The look of the page for Mermaid: its own themes, as GitHub draws them, `default` in a light look and `dark` in a dark one, in the
  // face of the page
  function look() {
    var style = getComputedStyle(document.documentElement);
    return { dark: style.colorScheme === 'dark', font: style.getPropertyValue('--font-sans').trim() };
  }

  // Draws a source in a look, with the options of its kind of diagram, and gives its SVG; or null, when in its turn `unwanted` says that
  // nobody asks for it any more
  function render(source, look, options, unwanted) {
    var turn = last.then(load).then(async function () {
      if (unwanted && unwanted()) return null;
      window.mermaid.initialize(Object.assign({
        startOnLoad: false,
        securityLevel: 'strict',
        suppressErrorRendering: true,
        theme: look.dark ? 'dark' : 'default',
        darkMode: look.dark,
        fontFamily: look.font,
        themeVariables: { fontFamily: look.font }
      }, options));
      var id = 'sh-mermaid-' + (++count);
      try {
        return (await window.mermaid.render(id, source)).svg;
      } catch (error) {
        // What Mermaid left in the page as it drew
        ['d' + id, id].forEach(function (left) { var node = document.getElementById(left); if (node) node.remove(); });
        throw error;
      }
    });
    last = turn.catch(function () {});
    return turn;
  }

  // A short reason: the first line of the error of Mermaid, and its last, which says what it expected
  function reason(error) {
    var lines = String((error && error.message) || error || 'unknown error').split('\n')
      .map(function (line) { return line.trim(); })
      .filter(function (line) { return line && !/^-*\^$/.test(line); });
    if (lines.length < 2) return lines[0] || 'unknown error';
    return lines[0] + ' ' + lines[lines.length - 1];
  }

  // Makes a node drawn one that opens the page of a key, with its tooltip
  function opens(node, name, key) {
    node.dataset.key = key;
    var tip = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    tip.textContent = 'Open ' + name;
    node.prepend(tip);
  }

  // What a click asks for, the page of the node under it, in a new regular tab with Ctrl, Cmd on macOS; or null beside the nodes that open one
  function asked(target, event) {
    var node = target.closest('.node[data-key]');
    return node && 'page:' + (event.ctrlKey || event.metaKey ? 1 : 0) + ':' + node.dataset.key;
  }

  return { look: look, render: render, reason: reason, opens: opens, asked: asked };
})();
"#;

/// The script of the diagrams: it watches the page for containers of diagrams, asks for Mermaid the first time it finds one, and draws
/// each whose source, or the look of the page, light or dark, changed since it drew it, in the themes of Mermaid, as GitHub draws them; a diagram that cannot be drawn shows its source and why.
const DIAGRAMS_SCRIPT: &str = r#"(function () {
  if (window.shDiagrams) return;
  var running = false, again = false, timer = null;

  function sourceOf(element) { return element.getAttribute('data-source') || ''; }
  function opensOf(element) { return element.getAttribute('data-opens') || ''; }
  // What a diagram is drawn of
  function contentOf(element) { return opensOf(element) + '\n' + sourceOf(element); }

  // The IDs of the actors of a source, drawn `id(["Name"])`
  function actorsOf(source) {
 
     return Array.from(source.matchAll(/([\w-]+)\s*\(\[/g), function (found) { return found[1]; });
  }

  // A click on a node that opens a page opens it, and closes the diagram expanded, which is over it
  function pressed(target, event) {
    var message = window.shMermaid.asked(target, event);
    if (!message) return;
    close();
    window.shDiagramSend(message);
  }

  function failed(element, source, error) {
    var code = document.createElement('pre');
    code.className = 'sh-code';
    code.textContent = source;
    var note = document.createElement('p');
    note.className = 'sh-diagram-note';
    note.textContent = 'The diagram could not be drawn: ' + window.shMermaid.reason(error);
    element.replaceChildren(code, note);
    element.dataset.state = 'failed';
  }

  async function draw() {
    if (running) { again = true; return; }
    running = true;
    try {
      do {
        again = false;
        var look = window.shMermaid.look();
        var signature = JSON.stringify(look);
        var stale = Array.prototype.filter.call(document.querySelectorAll('.sh-diagram'), function (element) {
          return element.shDrawn !== signature + '\n' + contentOf(element);
        });
        if (!stale.length) break;
        for (var at = 0; at < stale.length; at++) {
          var element = stale[at];
          if (!element.isConnected) continue;
          var source = sourceOf(element), content = contentOf(element);
          try {
            var svg = await window.shMermaid.render(source, look, { flowchart: { curve: 'basis', htmlLabels: true } });
            if (contentOf(element) !== content) { again = true; continue; }
            var stage = document.createElement('div');
            stage.className = 'sh-diagram-stage';
            stage.innerHTML = svg;
            var pages = JSON.parse(opensOf(element) || '{}'), actors = actorsOf(source);
            stage.querySelectorAll('.node').forEach(function (node) {
              var name = node.textContent.trim(), id = (node.id.match(/flowchart-(.+)-\d+$/) || [])[1];
              if (node.classList.contains('technology') || actors.indexOf(id) >= 0) return;
              if (Object.hasOwn(pages, name)) window.shMermaid.opens(node, name, pages[name]);
            });
            // Fit is where the style of the page puts it
            var zoomed = window.shZoom(stage, { home: function () { return { scale: 1, x: 0, y: 0 }; }, page: true, pressed: pressed });
            zoomed.fit();
            element.replaceChildren(stage, tools(element, zoomed));
            element.dataset.state = 'drawn';
          } catch (error) {
            failed(element, source, error);
          }
          element.shDrawn = signature + '\n' + content;
        }
      } while (again);
    } finally {
      running = false;
    }
  }

  // The line icons of the app, 16px, in `currentColor`
  var ICONS = {
    expand: '<path d="M9.5 2.5h4v4M13.5 2.5 9 7M6.5 13.5h-4v-4M2.5 13.5 7 9"/>',
    copy: '<rect x="5.5" y="5.5" width="8" height="8" rx="1"/><path d="M10.5 5.5V3.5a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2"/>',
    copied: '<path d="M3 8.5 6.5 12 13 4.5"/>',
    plus: '<path d="M8 3v10M3 8h10"/>',
    minus: '<path d="M3 8h10"/>',
    fit: '<path d="M2.5 6V3.5a1 1 0 0 1 1-1H6M10 2.5h2.5a1 1 0 0 1 1 1V6M13.5 10v2.5a1 1 0 0 1-1 1H10M6 13.5H3.5a1 1 0 0 1-1-1V10"/>',
    close: '<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>'
  };

  function button(name, title, act) {
    var it = document.createElement('button');
    it.type = 'button';
    it.className = 'sh-diagram-tool';
    it.title = title;
    it.setAttribute('aria-label', title);
    it.innerHTML = '<svg class="sh-i" viewBox="0 0 16 16" aria-hidden="true">' + ICONS[name] + '</svg>';
    it.addEventListener('click', function (event) { event.stopPropagation(); act(it); });
    return it;
  }

  // Copies the source of a diagram, its button a check for a moment after
  function copy(source, it) {
    var done = function () {
      it.innerHTML = '<svg class="sh-i" viewBox="0 0 16 16" aria-hidden="true">' + ICONS.copied + '</svg>';
      it.title = 'Copied';
      setTimeout(function () {
        it.innerHTML = '<svg class="sh-i" viewBox="0 0 16 16" aria-hidden="true">' + ICONS.copy + '</svg>';
        it.title = 'Copy the source';
      }, 1500);
    };
    var fallback = function () {
      var area = document.createElement('textarea');
      area.value = source;
      area.style.position = 'fixed';
      area.style.opacity = '0';
      document.body.appendChild(area);
      area.select();
      try { document.execCommand('copy'); done(); } finally { area.remove(); }
    };
    if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(source).then(done, fallback);
    else fallback();
  }

  // The tools of a diagram drawn, at its top right, shown on a hover
  function tools(element, zoomed) {
    var bar = document.createElement('div');
    bar.className = 'sh-diagram-tools';
    bar.appendChild(button('minus', 'Zoom out', function () { zoomed.zoom(1 / 1.25); }));
    bar.appendChild(button('plus', 'Zoom in', function () { zoomed.zoom(1.25); }));
    bar.appendChild(button('fit', 'Fit', zoomed.fit));
    bar.appendChild(button('expand', 'Expand', function () { expand(element); }));
    bar.appendChild(button('copy', 'Copy the source', function (it) { copy(sourceOf(element), it); }));
    return bar;
  }

  // The diagram over the window, fit to it: the wheel or + and - zoom it at the pointer or the centre, a drag moves it, Fit fits it
  // again; Escape, the close, or a click outside it closes it
  var open = null;
  function expand(element) {
    var drawn = element.querySelector('.sh-diagram-stage > svg');
    if (!drawn) return;
    close();
    var box = drawn.viewBox && drawn.viewBox.baseVal;
    var width = box && box.width ? box.width : drawn.getBoundingClientRect().width;
    var height = box && box.height ? box.height : drawn.getBoundingClientRect().height;
    var overlay = document.createElement('div');
    overlay.className = 'sh-diagram-overlay';
    var panel = document.createElement('div');
    panel.className = 'sh-diagram-panel';
    panel.setAttribute('role', 'dialog');
    panel.setAttribute('aria-label', 'Diagram');
    var bar = document.createElement('div');
    bar.className = 'sh-diagram-bar';
    var view = document.createElement('div');
    view.className = 'sh-diagram-view';
    var svg = drawn.cloneNode(true);
    svg.removeAttribute('style');
    svg.setAttribute('width', width);
    svg.setAttribute('height', height);
    view.appendChild(svg);
    var zoomed = window.shZoom(view, {
      home: function () {
        var room = view.getBoundingClientRect();
        var scale = Math.min((room.width - 48) / width, (room.height - 48) / height, 4);
        return { scale: scale, x: (room.width - width * scale) / 2, y: (room.height - height * scale) / 2 };
      },
      pressed: pressed
    });
    var zoom = zoomed.zoom, fit = zoomed.fit;
    bar.appendChild(button('minus', 'Zoom out (-)', function () { zoom(1 / 1.25); }));
    bar.appendChild(button('plus', 'Zoom in (+)', function () { zoom(1.25); }));
    bar.appendChild(button('fit', 'Fit (0)', fit));
    bar.appendChild(button('copy', 'Copy the source', function (it) { copy(sourceOf(element), it); }));
    bar.appendChild(button('close', 'Close (Escape)', close));
    overlay.addEventListener('click', function (event) { if (event.target === overlay) close(); });
    panel.appendChild(bar);
    panel.appendChild(view);
    overlay.appendChild(panel);
    document.body.appendChild(overlay);
    open = { overlay: overlay, zoom: zoom, fit: fit, again: function () { if (open) fit(); } };
    window.addEventListener('resize', open.again);
    fit();
  }

  function close() {
    if (!open) return;
    window.removeEventListener('resize', open.again);
    open.overlay.remove();
    open = null;
  }

  // Before the keys of the window, so that Escape closes the diagram alone
  window.addEventListener('keydown', function (event) {
    if (!open || event.ctrlKey || event.metaKey) return;
    if (event.key === 'Escape') close();
    else if (event.key === '+' || event.key === '=') open.zoom(1.25);
    else if (event.key === '-') open.zoom(1 / 1.25);
    else if (event.key === '0') open.fit();
    else return;
    event.preventDefault();
    event.stopPropagation();
  }, true);

  function later() {
    if (timer) return;
    timer = setTimeout(function () { timer = null; draw(); }, 30);
  }

  new MutationObserver(later).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['data-source', 'data-opens'] });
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
    fn nodes_that_open_a_page() {
        let nodes: NodePages = ["Hub", "Tabs"].into_iter().map(|name| (name.to_string(), format!("project/p/architecture/{name}"))).collect();
        assert_eq!(opened_by("flowchart TD\n  hub[\"Hub\"]\n  hub --> git[\"Git\"]", &nodes).into_keys().collect::<Vec<_>>(), ["Hub"]);
    }

    #[test]
    fn messages_of_a_click() {
        assert_eq!(page_asked("page:0:shop:menu/Article"), Some(("shop:menu/Article".to_string(), false)));
        assert_eq!(page_asked("page:1:project/p/architecture/Hub"), Some(("project/p/architecture/Hub".to_string(), true)));
        assert_eq!(page_asked("loaded:120"), None);
    }

    #[test]
    fn diagram_blocks() {
        assert!(is_diagram("mermaid"));
        assert!(is_diagram(" mermaid title"));
        assert!(!is_diagram("json"));
        assert!(!is_diagram(""));
        assert!(MERMAID.contains("globalThis[\"mermaid\"]"));
        // The script loads it from where it is served
        assert!(MERMAID_SCRIPT.contains(&format!("'/{MERMAID_PATH}/mermaid.min.js'")));
    }
}
