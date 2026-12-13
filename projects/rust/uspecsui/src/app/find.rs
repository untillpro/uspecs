//! Find in the page: Ctrl+F, Cmd+F on macOS, opens a box at the top right of the editor, wherever the focus is, the text selected in
//! it; every match on the page of the active tab is marked, case aside and literal, by the CSS Custom Highlight API, which changes no
//! node of the page, at most `LIMIT`; the current one stronger and in view, with `3 of 12`, or `No results`. Enter and F3 go to the
//! next, Shift+Enter and Shift+F3 to the one before, and Escape closes it and its marks; another tab, or a page that changes, is found
//! again. A match in a folded section or path is counted, its body drawn hidden, and unfolded when stepped to. Ctrl+Shift+F focuses the
//! search of the tree by contents instead.

use super::*;

/// The script of Find in the page, run once: its box, outside the nodes that Dioxus draws, its keys, and its marks; it sends
/// `contents` for Ctrl+Shift+F, and `unfold:<key>` for a folded section or path that holds the match stepped to.
const FIND_SCRIPT: &str = r#"
(function () {
  if (window.shFind) return;
  var LIMIT = 2000;
  var mac = /Mac/.test(navigator.platform);
  var box = null, input = null, count = null;
  var ranges = [], current = -1, text = '', timer = null, pending = null;
  var supported = typeof Highlight !== 'undefined' && CSS.highlights;

  function page() { return document.querySelector('main.page'); }

  function build() {
    box = document.createElement('div');
    box.className = 'sh-findbox';
    box.setAttribute('role', 'search');
    box.innerHTML =
      '<input type="text" placeholder="Find" aria-label="Find in the page" spellcheck="false" autocomplete="off" writingsuggestions="false">' +
      '<span class="n" aria-live="polite"></span>' +
      '<button class="sh-iconbtn prev" title="Previous match (Shift+Enter)" aria-label="Previous match">' +
      '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 10l4-4 4 4"/></svg></button>' +
      '<button class="sh-iconbtn next" title="Next match (Enter)" aria-label="Next match">' +
      '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4"/></svg></button>' +
      '<button class="sh-iconbtn close" title="Close (Escape)" aria-label="Close">' +
      '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8"/></svg></button>';
    document.body.appendChild(box);
    input = box.querySelector('input');
    count = box.querySelector('.n');
    input.addEventListener('input', function () { text = input.value; find(true); });
    input.addEventListener('keydown', function (event) {
      if (event.key === 'Enter') { event.preventDefault(); step(event.shiftKey ? -1 : 1); }
      if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(); }
    });
    box.querySelector('.prev').addEventListener('click', function () { step(-1); });
    box.querySelector('.next').addEventListener('click', function () { step(1); });
    box.querySelector('.close').addEventListener('click', close);
    box.addEventListener('click', function (event) { event.stopPropagation(); });
    window.addEventListener('resize', place);
  }

  // At the top right of the editor, over the page, as an editor has its find box
  function place() {
    var scroller = page();
    if (!box || !scroller) return;
    var rect = scroller.getBoundingClientRect();
    box.style.top = (rect.top + 8) + 'px';
    box.style.right = Math.max(8, window.innerWidth - rect.right + 20) + 'px';
  }

  function open() {
    if (!box) build();
    var picked = String(window.getSelection ? window.getSelection() : '').trim();
    if (picked && picked.indexOf('\n') < 0 && picked.length <= 200 && !box.contains(document.activeElement)) {
      input.value = picked;
      text = picked;
    }
    box.hidden = false;
    place();
    input.focus();
    input.select();
    find(true);
  }

  function close() {
    if (!box || box.hidden) return;
    box.hidden = true;
    ranges = [];
    current = -1;
    if (supported) { CSS.highlights.delete('sh-find'); CSS.highlights.delete('sh-find-current'); }
  }

  function shown() { return box && !box.hidden; }

  // The text nodes of the page, but those of what is not text to read, and the matches in their text taken whole, so that a match may
  // span the tokens of colored code
  function find(fresh) {
    if (!shown()) return;
    var scroller = page();
    ranges = [];
    var needle = text.toLowerCase();
    if (scroller && needle) {
      var nodes = [], starts = [], whole = '';
      var walker = document.createTreeWalker(scroller, NodeFilter.SHOW_TEXT, {
        acceptNode: function (node) {
          var parent = node.parentElement;
          if (!parent || parent.closest('script, style, svg, .sh-iconbtn, .gutter, [aria-hidden="true"]')) return NodeFilter.FILTER_REJECT;
          return NodeFilter.FILTER_ACCEPT;
        }
      });
      for (var node = walker.nextNode(); node; node = walker.nextNode()) {
        nodes.push(node);
        starts.push(whole.length);
        whole += node.data;
      }
      var lower = whole.toLowerCase();
      if (lower.length !== whole.length) lower = whole;
      var at = 0;
      function locate(offset) {
        var lo = 0, hi = starts.length - 1;
        while (lo < hi) {
          var mid = (lo + hi + 1) >> 1;
          if (starts[mid] <= offset) lo = mid; else hi = mid - 1;
        }
        return lo;
      }
      while ((at = lower.indexOf(needle, at)) >= 0 && ranges.length < LIMIT) {
        var a = locate(at), b = locate(at + needle.length - 1);
        var range = document.createRange();
        range.setStart(nodes[a], at - starts[a]);
        range.setEnd(nodes[b], at + needle.length - starts[b]);
        ranges.push(range);
        at += needle.length;
      }
    }
    if (fresh) {
      current = ranges.length ? first() : -1;
    } else if (current >= ranges.length) {
      current = ranges.length - 1;
    }
    paint(fresh);
  }

  // The first match at or under the top of the page in view, as an editor starts from where one reads
  function first() {
    var scroller = page();
    var top = scroller ? scroller.getBoundingClientRect().top : 0;
    for (var i = 0; i < ranges.length; i++) {
      var rect = ranges[i].getBoundingClientRect();
      if (rect.height && rect.bottom >= top) return i;
    }
    return 0;
  }

  function paint(scroll) {
    if (supported) {
      CSS.highlights.set('sh-find', new Highlight(...ranges));
      if (current >= 0) CSS.highlights.set('sh-find-current', new Highlight(ranges[current]));
      else CSS.highlights.delete('sh-find-current');
    }
    var capped = ranges.length >= LIMIT ? '+' : '';
    count.textContent = !text ? '' : ranges.length ? (current + 1) + ' of ' + ranges.length + capped : 'No results';
    box.classList.toggle('none', !!text && !ranges.length);
    if (scroll && current >= 0) reveal();
  }

  // The current match in view, its folded sections and paths unfolded first, outer first
  function reveal() {
    var range = ranges[current];
    var element = range.startContainer.parentElement;
    var folded = [];
    for (var at = element && element.closest('.folded[data-fold]'); at; at = at.parentElement && at.parentElement.closest('.folded[data-fold]')) {
      folded.unshift(at.getAttribute('data-fold'));
    }
    if (folded.length) {
      pending = current;
      folded.forEach(function (key) { window.shFindSend('unfold:' + key); });
      return;
    }
    var rect = range.getBoundingClientRect();
    var scroller = page();
    if (!scroller || !rect.height) { if (element) element.scrollIntoView({ block: 'center' }); return; }
    var view = scroller.getBoundingClientRect();
    if (rect.top < view.top + 60 || rect.bottom > view.bottom - 20) {
      scroller.scrollTop += rect.top - view.top - view.height / 2;
    }
    // A wide line, as of a file, scrolled sideways to it too
    var wide = element.closest('pre, .sh-file');
    if (wide && wide.scrollWidth > wide.clientWidth) {
      var side = wide.getBoundingClientRect();
      if (rect.left < side.left || rect.right > side.right) wide.scrollLeft += rect.left - side.left - side.width / 3;
    }
  }

  function step(by) {
    if (!shown()) { open(); return; }
    if (!ranges.length) return;
    current = (current + by + ranges.length) % ranges.length;
    paint(true);
  }

  // Another tab, or the page changed: found again, the current match kept by its place, and shown once what it unfolded is drawn
  new MutationObserver(function (records) {
    if (!shown()) return;
    if (records.every(function (record) { return box.contains(record.target); })) return;
    clearTimeout(timer);
    timer = setTimeout(function () {
      find(false);
      if (pending !== null) { current = Math.min(pending, ranges.length - 1); pending = null; paint(true); }
    }, 120);
  }).observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ['hidden', 'style', 'class'] });

  window.addEventListener('keydown', function (event) {
    var mod = mac ? event.metaKey : event.ctrlKey;
    var key = event.key.toLowerCase();
    if (mod && !event.altKey && key === 'f') {
      event.preventDefault();
      if (event.shiftKey) { close(); window.shFindSend('contents'); } else { open(); }
      return;
    }
    if (event.key === 'F3' && text) {
      event.preventDefault();
      step(event.shiftKey ? -1 : 1);
      return;
    }
    if (event.key === 'Escape' && shown() && (box.contains(document.activeElement) || !document.activeElement || document.activeElement === document.body)) {
      close();
    }
  }, true);

  window.shFind = { open: open, close: close };
})();
"#;

/// Installs Find in the page once, and does what its script asks: the search of the tree by contents, focused, or a folded section or
/// path unfolded, by its key.
pub(super) fn use_find(state: State) {
    use_hook(move || {
        spawn(async move {
            let mut messages = document::eval(&format!(
                r#"
                window.shFindSend = (message) => dioxus.send(message);
                {FIND_SCRIPT}
                await new Promise(() => {{}});
                "#
            ));
            while let Ok(message) = messages.recv::<String>().await {
                if message == "contents" {
                    let mut layout = state.layout;
                    if layout.peek().sidebar_hidden {
                        layout.write().sidebar_hidden = false;
                    }
                    let mut by = state.search_by;
                    by.set(SearchBy::Contents);
                    let _ = document::eval("setTimeout(() => { const input = document.getElementById('tree-search'); input?.focus(); input?.select(); }, 40);");
                } else if let Some(key) = message.strip_prefix("unfold:") {
                    state.set_folded(key, false);
                }
            }
        });
    });
}
