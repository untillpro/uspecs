//! The diagrams of the pages: a fenced block of `mermaid`, in the body of an item or in the Markdown of a page of the specifications hub, such as
//! `## Flows` of a project, is a container with its source, which a script of the page draws as its diagram, in the colours of the look
//! and the appearance, and draws again when its source or the look or the appearance changes; a block that Mermaid cannot read shows
//! its source as code, with why under it. A diagram drawn has its tools at its top right on a hover, as GitHub has them: Expand, which
//! opens it over the window, fit to it, to zoom and move, and Copy, which copies its source.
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
            element.appendChild(tools(element));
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
  function tools(element) {
    var bar = document.createElement('div');
    bar.className = 'sh-diagram-tools';
    bar.appendChild(button('expand', 'Expand', function () { expand(element); }));
    bar.appendChild(button('copy', 'Copy the source', function (it) { copy(sourceOf(element), it); }));
    return bar;
  }

  // The diagram over the window, fit to it: the wheel or + and - zoom it at the pointer or the centre, a drag moves it, Fit fits it
  // again; Escape, the close, or a click outside it closes it
  var open = null;
  function expand(element) {
    var drawn = element.querySelector(':scope > svg');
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
    var scale = 1, x = 0, y = 0;
    function place() { svg.style.transform = 'translate(' + x + 'px, ' + y + 'px) scale(' + scale + ')'; }
    function fit() {
      var room = view.getBoundingClientRect();
      scale = Math.min((room.width - 48) / width, (room.height - 48) / height, 4);
      x = (room.width - width * scale) / 2;
      y = (room.height - height * scale) / 2;
      place();
    }
    function zoom(by, cx, cy) {
      var room = view.getBoundingClientRect();
      if (cx === undefined) { cx = room.width / 2; cy = room.height / 2; }
      var next = Math.min(Math.max(scale * by, 0.1), 10);
      x = cx - (cx - x) * next / scale;
      y = cy - (cy - y) * next / scale;
      scale = next;
      place();
    }
    bar.appendChild(button('minus', 'Zoom out (-)', function () { zoom(1 / 1.25); }));
    bar.appendChild(button('plus', 'Zoom in (+)', function () { zoom(1.25); }));
    bar.appendChild(button('fit', 'Fit (0)', fit));
    bar.appendChild(button('copy', 'Copy the source', function (it) { copy(sourceOf(element), it); }));
    bar.appendChild(button('close', 'Close (Escape)', close));
    view.addEventListener('wheel', function (event) {
      event.preventDefault();
      var room = view.getBoundingClientRect();
      zoom(Math.exp(-event.deltaY * 0.0015), event.clientX - room.left, event.clientY - room.top);
    }, { passive: false });
    var from = null;
    view.addEventListener('pointerdown', function (event) {
      from = { px: event.clientX, py: event.clientY, x: x, y: y };
      view.setPointerCapture(event.pointerId);
      view.classList.add('moving');
    });
    view.addEventListener('pointermove', function (event) {
      if (!from) return;
      x = from.x + event.clientX - from.px;
      y = from.y + event.clientY - from.py;
      place();
    });
    var stop = function () { from = null; view.classList.remove('moving'); };
    view.addEventListener('pointerup', stop);
    view.addEventListener('pointercancel', stop);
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
    if (!open) return;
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
