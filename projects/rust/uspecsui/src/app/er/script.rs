//! The script of the ER diagrams, the same on the page of a model and in the window of its diagram: it draws each, and tells of the clicks.

use super::*;

/// What a diagram, or its window, asks the main window for: the page of an entity, in a new regular tab or not; or the next zoom, a key of it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Asked {
    Page { key: String, regular: bool },
    Zoom(i8),
}

impl Asked {
    /// A message of the script, a click on a box, `page:0:shop:Order`, or `page:1:shop:Order` with Ctrl; none for any other.
    fn read(message: &str) -> Option<Asked> {
        let (ctrl, key) = message.strip_prefix("page:")?.split_once(':')?;
        Some(Asked::Page { key: key.to_string(), regular: ctrl == "1" })
    }
}

/// Installs the script once, in the page of a window that `serve_mermaid` serves Mermaid to.
pub(super) fn use_er_script(mut asked: impl FnMut(Asked) + 'static) {
    use_hook(move || {
        spawn(async move {
            let mut messages = document::eval(&format!(
                r#"
                window.shErSend = (message) => dioxus.send(message);
                window.shMermaidSend = window.shMermaidSend || window.shErSend;
                {ZOOM_SCRIPT}
                {MERMAID_SCRIPT}
                {ER_SCRIPT}
                await new Promise(() => {{}});
                "#
            ));
            while let Ok(message) = messages.recv::<String>().await {
                match Asked::read(&message) {
                    Some(what) => asked(what),
                    None => log_mermaid(&message),
                }
            }
        });
    });
}

/// The script of the ER diagrams: it watches the page for their views, `.sh-er-view`, and draws each into it, of the JSON in its
/// `data-er`, `Drawn`, when that or the look of the page changes. A preview, `.preview`, is as high as its whole diagram, 420 pixels at
/// most, whatever its filter keeps; any other view fills a window. A click on a box asks for the page of its entity, and `shZoom` zooms and
/// moves the diagram, which `window.shEr` zooms and fits too, for its buttons.
const ER_SCRIPT: &str = r#"(function () {
  if (window.shEr) return;
  // The options of Mermaid for the diagram, with the sizes of its text, as it measures it, and boxes high enough for the line of a link
  // to itself; the least and the most that a preview is high; and the air around a diagram that is fit
  var OPTIONS = {
    er: { diagramPadding: 16, minEntityWidth: 80, nodeSpacing: 46, rankSpacing: 90 },
    themeCSS: '.node .label { font-size: 14px; } .edgeLabel .label, .edgeLabel p { font-size: 12px; }'
  };
  var LEAST = 120, MOST = 420, ROOM = 24;
  var timer = null, wholes = {};

  function views() { return Array.prototype.slice.call(document.querySelectorAll('.sh-er-view')); }
  function isPreview(view) { return view.classList.contains('preview'); }

  // The diagram whole, in the middle of its view
  function home(view) {
    var size = view.shSize, width = view.clientWidth, height = view.clientHeight;
    if (!size || !width || !height) return null;
    var scale = Math.min(1.1, (width - ROOM) / size.width, (height - ROOM) / size.height);
    return { scale: scale, x: (width - size.width * scale) / 2, y: (height - size.height * scale) / 2 };
  }

  // A preview as high as its whole diagram is at its width, so that the page stays still while the filter narrows it
  function raise(view) {
    var whole = wholes[view.dataset.key];
    if (!isPreview(view) || !whole || !view.clientWidth) return;
    var height = whole.height * Math.min(1, (view.clientWidth - ROOM) / whole.width) + ROOM + 8;
    view.style.height = Math.round(Math.min(MOST, Math.max(LEAST, height))) + 'px';
  }

  // In the next frame, as the height of a preview, set while the sizes are told, is an error of the page
  var sized = new ResizeObserver(function (entries) {
    requestAnimationFrame(function () {
      entries.forEach(function (entry) {
        raise(entry.target);
        if (!entry.target.shZoom.moved()) entry.target.shZoom.fit();
      });
    });
  });

  function noted(view, text) {
    var note = document.createElement('p');
    note.className = 'none';
    note.textContent = text;
    view.shSize = null;
    view.replaceChildren(note);
    view.shZoom.fit();
  }

  async function draw(view) {
    var data = view.dataset.er || '', look = window.shMermaid.look();
    var asked = JSON.stringify(look) + '\n' + data;
    if (view.shAsked === asked) return;
    view.shAsked = asked;
    var late = function () { return view.shAsked !== asked || !view.isConnected; };
    var drawn = JSON.parse(data);
    // A diagram asked for again in another look alone stays where one moved it
    var stays = view.shDrawn === data && view.shZoom.moved();
    if (!drawn.source) {
      noted(view, drawn.note);
      view.shDrawn = data;
      return;
    }
    try {
      var svg = await window.shMermaid.render(drawn.source, look, OPTIONS, late);
      if (svg === null || late()) return;
      view.innerHTML = svg;
      var element = view.querySelector('svg'), box = element.viewBox.baseVal;
      view.shSize = { width: box.width, height: box.height };
      element.setAttribute('width', box.width);
      element.setAttribute('height', box.height);
      var boxes = {};
      drawn.boxes.forEach(function (one) { boxes[one.name] = one; });
      view.querySelectorAll('.node').forEach(function (node) {
        var one = boxes[node.textContent.trim()];
        if (!one) return;
        node.dataset.key = one.key;
        node.classList.toggle('other', one.other);
        node.classList.toggle('hit', one.hit);
        var tip = document.createElementNS('http://www.w3.org/2000/svg', 'title');
        tip.textContent = 'Open ' + one.name;
        node.prepend(tip);
      });
      view.shDrawn = data;
      if (drawn.whole && isPreview(view)) wholes[view.dataset.key] = view.shSize;
      raise(view);
      if (stays) view.shZoom.place(); else view.shZoom.fit();
    } catch (error) {
      if (late()) return;
      noted(view, 'The diagram could not be drawn: ' + window.shMermaid.reason(error));
      window.shErSend('the ER diagram was not drawn: ' + window.shMermaid.reason(error));
    }
  }

  // A view new on the page takes its height at once, and is drawn after a pause, as one types in the filter
  function look() {
    views().forEach(function (view) {
      if (view.shSeen) return;
      view.shSeen = true;
      view.shZoom = window.shZoom(view, { home: function () { return home(view); }, page: isPreview(view), pressed: ask });
      raise(view);
      sized.observe(view);
      draw(view);
    });
    clearTimeout(timer);
    timer = setTimeout(function () { views().forEach(draw); }, 120);
  }

  function ask(target, event) {
    var node = target.closest('.node[data-key]');
    if (node) window.shErSend('page:' + (event.ctrlKey ? 1 : 0) + ':' + node.dataset.key);
  }

  function zoom(by) { views().forEach(function (view) { view.shZoom.zoom(by); }); }
  function fit() { views().forEach(function (view) { view.shZoom.fit(); }); }

  // The keys of the zoom alone, where the diagram fills the window, and not while one types in its filter
  window.addEventListener('keydown', function (event) {
    if (event.ctrlKey || event.metaKey || event.altKey || event.target.closest('input') || !views().some(function (view) { return !isPreview(view); })) return;
    if (event.key === '+' || event.key === '=') zoom(1.25);
    else if (event.key === '-') zoom(0.8);
    else if (event.key === '0') fit();
  });

  new MutationObserver(look).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['data-er'] });
  new MutationObserver(look).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-look'] });
  window.matchMedia('(prefers-color-scheme: light)').addEventListener('change', look);
  window.shEr = { fit: fit, zoom: zoom };
  look();
})();
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_of_the_script() {
        assert_eq!(Asked::read("page:0:shop:menu/Article"), Some(Asked::Page { key: "shop:menu/Article".to_string(), regular: false }));
        assert_eq!(Asked::read("page:1:shop:Order"), Some(Asked::Page { key: "shop:Order".to_string(), regular: true }));
        assert_eq!(Asked::read("loaded:120"), None);
    }
}
