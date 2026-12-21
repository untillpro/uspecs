//! The frame of the section Components: its style, its script, and the script of the page that loads it once it shows and talks to it.

/// The tokens of uspecsui that the cards are drawn with, which the page tells the frame as it opens and as the appearance changes; the
/// frame names each `--sh-<name>`, so that none meets a token of the design system drawn in it.
pub(super) const CARD_TOKENS: [&str; 27] = [
    "font-size-caps",
    "neutral-weak",
    "radius-pill",
    "size-caps-tracking",
    "space-0-5",
    "space-1",
    "space-2",
    "space-3",
    "space-4",
    "size-menu-w",
    "size-line",
    "line",
    "radius-md",
    "radius-xs",
    "canvas",
    "accent",
    "accent-weak",
    "row-h",
    "surface",
    "text",
    "text-muted",
    "text-faint",
    "font-size-small",
    "font-size-body",
    "leading-small",
    "font-mono",
    "font-sans",
];

/// The guard of the frame, before the files of the design systems: a second definition of a custom element is skipped, as the extensions
/// of the channels of several products that take a design system of the Library may define the same tag.
pub(super) const CARDS_DEFINE_GUARD: &str = "(function () { var define = customElements.define.bind(customElements); customElements.define = function (name, made, options) { if (!customElements.get(name)) define(name, made, options); }; })();";

/// The style of the cards, in the frame, after the files of the design system, the look of the page of uspecsui by its tokens: a grid of
/// cards, each a box of its thumbnail, on the ground of the side bar, then its name, its tag, its clause, when to choose it, after its
/// label in small capitals, and how it is used; what floats
/// over a window, a menu or a bubble, drawn in its place in the box; the drawings that the thumbnails are taken from out of sight.
pub(super) const CARDS_FRAME_STYLE: &str = r#"
html, body.sh-thumbs { margin: 0 !important; padding: 0 !important; background: transparent !important; overflow: hidden !important; display: block !important; min-height: 0 !important; height: auto !important; }
#sh-hosts { position: fixed; left: 0; top: 0; width: 960px; height: 0; overflow: hidden; visibility: hidden; pointer-events: none; }
.sh-body { font: 400 var(--sh-font-size-body)/20px var(--sh-font-sans); color: var(--sh-text); text-align: left; -webkit-font-smoothing: antialiased; }
.sh-group { padding-top: var(--sh-space-3); border-top: var(--sh-size-line) solid var(--sh-line); }
.sh-group + .sh-group { margin-top: var(--sh-space-4); }
.sh-group[hidden], .sh-sub[hidden] { display: none; }
.sh-ghead { display: flex; align-items: center; gap: var(--sh-space-2); margin: 0 0 var(--sh-space-3); color: var(--sh-text-muted); cursor: pointer; user-select: none; }
.sh-ghead .sh-tw { display: inline-flex; }
.sh-ghead svg { flex: none; width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.4; stroke-linecap: round; stroke-linejoin: round; }
.sh-ghead h2 { margin: 0; font: 600 var(--sh-font-size-caps)/var(--sh-leading-small) var(--sh-font-sans); letter-spacing: var(--sh-size-caps-tracking); text-transform: uppercase; }
.sh-count { display: inline-block; min-width: 18px; height: 16px; padding: 0 5px; border-radius: var(--sh-radius-pill); background: var(--sh-neutral-weak); color: var(--sh-text-muted); font: 500 11px/16px var(--sh-font-sans); text-align: center; }
.sh-group.sh-closed > .sh-ghead { margin-bottom: 0; }
.sh-group.sh-closed > :not(.sh-ghead) { display: none; }
.sh-gsub .sh-n { color: var(--sh-text-faint); font-weight: 400; font-size: var(--sh-font-size-small); }
.sh-gsub { display: flex; align-items: baseline; gap: var(--sh-space-2); margin: var(--sh-space-3) 0 var(--sh-space-2); font: 600 var(--sh-font-size-small)/var(--sh-leading-small) var(--sh-font-sans); color: var(--sh-text-muted); }
.sh-cards + .sh-sub .sh-gsub { margin-top: var(--sh-space-3); }
.sh-cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(calc(var(--sh-size-menu-w) - var(--sh-space-4)), 1fr)); gap: var(--sh-space-3); padding: 1px; font: 400 var(--sh-font-size-body)/20px var(--sh-font-sans); color: var(--sh-text); text-align: left; -webkit-font-smoothing: antialiased; }
.sh-cards > .sh-card { display: flex; flex-direction: column; overflow: hidden; border: var(--sh-size-line) solid var(--sh-line); border-radius: var(--sh-radius-md); background: var(--sh-canvas); cursor: pointer; }
.sh-cards > .sh-card:hover { border-color: var(--sh-accent); }
.sh-cards > .sh-card[hidden] { display: none; }
.sh-cards .sh-thumb { position: relative; height: calc(var(--sh-row-h) * 4 + var(--sh-space-2)); padding: var(--sh-space-2); overflow: hidden; border-bottom: var(--sh-size-line) solid var(--sh-line); background: var(--sh-surface); contain: strict; }
.sh-cards .sh-stage { position: absolute; top: 0; left: 0; width: max-content; transform-origin: 0 0; pointer-events: none; }
.sh-cards .sh-stage > * { position: static; inset: auto; }
.sh-cards .sh-none { position: absolute; inset: 0; display: grid; place-items: center; padding: 0 var(--sh-space-3); color: var(--sh-text-faint); font: 400 var(--sh-font-size-small)/var(--sh-leading-small) var(--sh-font-sans); text-align: center; }
.sh-cards .sh-meta { padding: var(--sh-space-2) var(--sh-space-3); }
.sh-cards .sh-name { display: flex; flex-direction: column; margin: 0; }
.sh-cards .sh-name b { font-weight: 600; }
.sh-cards .sh-name code { padding: 0; background: none; color: var(--sh-text-muted); font: 400 var(--sh-font-size-small)/var(--sh-leading-small) var(--sh-font-mono); }
.sh-cards .sh-what { display: -webkit-box; margin: var(--sh-space-0-5) 0 0; overflow: hidden; color: var(--sh-text-muted); font-size: var(--sh-font-size-small); line-height: var(--sh-leading-small); -webkit-line-clamp: 2; -webkit-box-orient: vertical; }
.sh-cards .sh-when { display: -webkit-box; margin: var(--sh-space-1) 0 0; overflow: hidden; color: var(--sh-text-muted); font-size: var(--sh-font-size-small); line-height: var(--sh-leading-small); -webkit-line-clamp: 2; -webkit-box-orient: vertical; }
.sh-cards .sh-when b { margin-right: var(--sh-space-1); color: var(--sh-text-faint); font: 600 var(--sh-font-size-caps)/var(--sh-leading-small) var(--sh-font-sans); letter-spacing: var(--sh-size-caps-tracking); text-transform: uppercase; }
.sh-cards .sh-used { margin-top: var(--sh-space-1); color: var(--sh-text-faint); font-size: var(--sh-font-size-small); line-height: var(--sh-leading-small); }
.sh-cards .sh-meta mark { border-radius: var(--sh-radius-xs); background: var(--sh-accent-weak); color: var(--sh-text); }
"#;

/// The script of the page, run once: a frame of the section Components, `iframe[data-sh-cards]`, is loaded from its `data-srcdoc` once
/// it comes into view, and again as that changes once it has shown; it is told the tokens of uspecsui as it opens and as the
/// appearance changes, and the text searched, `data-query`, as it opens and as it changes, and the groups folded, which it keeps per
/// design system, by `data-key`, while the window is open; and it tells its height, the groups folded, and where each group is, which
/// the page marks with an anchor beside it for the bar of its sections; `shReachGroup` opens a group and scrolls the page to it.
pub(super) const CARDS_PAGE_SCRIPT: &str = r#"(function () {
  if (window.shCards) return;
  window.shCards = true;
  var names = __TOKENS__;
  var folds = {};
  function tokens() {
    var style = getComputedStyle(document.documentElement);
    var found = {};
    names.forEach(function (name) { found[name] = style.getPropertyValue('--' + name).trim(); });
    return found;
  }
  function frames() { return document.querySelectorAll('iframe[data-sh-cards]'); }
  function tell(frame, message) { if (frame.contentWindow) frame.contentWindow.postMessage(message, '*'); }
  function load(frame) {
    if (frame.dataset.seen && frame.getAttribute('srcdoc') !== frame.dataset.srcdoc) frame.setAttribute('srcdoc', frame.dataset.srcdoc);
  }
  var seen = new IntersectionObserver(function (entries) {
    entries.forEach(function (entry) {
      if (entry.isIntersecting) {
        entry.target.dataset.seen = '1';
        load(entry.target);
      }
    });
  }, { rootMargin: '200px' });
  var watched = new WeakSet();
  function watch() {
    frames().forEach(function (frame) {
      if (!watched.has(frame)) {
        watched.add(frame);
        seen.observe(frame);
      }
    });
  }
  function inside(node) {
    if (node.nodeType !== 1) return [];
    return node.matches('iframe[data-sh-cards]') ? [node] : Array.prototype.slice.call(node.querySelectorAll('iframe[data-sh-cards]'));
  }
  new MutationObserver(function (records) {
    var added = false;
    records.forEach(function (record) {
      if (record.type !== 'attributes') {
        added = true;
        record.removedNodes.forEach(function (node) {
          inside(node).forEach(function (frame) {
            seen.unobserve(frame);
            watched.delete(frame);
            unplace(null);
          });
        });
      } else if (record.attributeName === 'data-srcdoc') {
        unplace(record.target);
        load(record.target);
      } else if (record.attributeName === 'data-query') {
        tell(record.target, { uspecsuiQuery: record.target.dataset.query || '' });
      }
    });
    if (added) watch();
  }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-srcdoc', 'data-query'] });
  // The appearance, the theme and the look, as attributes of the root of the page
  function retell() {
    var told = tokens();
    frames().forEach(function (frame) { tell(frame, { uspecsuiTokens: told }); });
  }
  new MutationObserver(retell).observe(document.documentElement, { attributes: true });
  // The theme of the system, which the appearance System follows with no attribute changed
  window.matchMedia('(prefers-color-scheme: light)').addEventListener('change', retell);
  window.addEventListener('message', function (event) {
    var data = event.data;
    if (!data || !data.uspecsuiCards) return;
    var frame = Array.prototype.find.call(frames(), function (one) { return one.contentWindow === event.source; });
    if (!frame) return;
    if (data.ready) {
      delete frame.dataset.placed;
      tell(frame, { uspecsuiTokens: tokens(), uspecsuiFolded: folds[frame.dataset.key] || [], uspecsuiQuery: frame.dataset.query || '' });
    }
    if (data.height != null) frame.style.height = data.height + 'px';
    if (Array.isArray(data.folded)) folds[frame.dataset.key] = data.folded.filter(function (name) { return typeof name === 'string'; });
    if (Array.isArray(data.groups)) place(frame, data.groups, !!data.searched);
    if (data.input) settling = null;
  });
  // The pill of a group in the bar of the sections of the page
  function pill(name) {
    var bar = document.querySelector('main.page .sh-secbar');
    return bar ? Array.prototype.find.call(bar.querySelectorAll('a[data-group]'), function (link) { return link.dataset.group === name; }) : null;
  }
  // Where each group of a frame is, an anchor each beside the frame, by the id of its pill, so that the bar marks the group in view as it
  // marks a section; and its pill, its count, how many the search shows of how many, dimmed when it shows none
  // The tally and the dimming of a pill are attributes that the page script alone sets, as its text and its class are drawn by the app
  function unplace(frame) {
    var holder = frame && frame.parentElement;
    document.querySelectorAll(holder ? '.sh-anchor' : 'main.page .sh-anchor').forEach(function (anchor) { if (!holder || anchor.parentElement === holder) anchor.remove(); });
    document.querySelectorAll('main.page .sh-secbar a[data-group]').forEach(function (link) {
      link.removeAttribute('data-tally');
      link.removeAttribute('data-dim');
    });
    if (frame) delete frame.dataset.placed;
  }
  function place(frame, groups, searched) {
    var kept = [];
    groups.forEach(function (group) {
      var link = pill(group.name);
      if (!link) return;
      var anchor = document.getElementById(link.dataset.section);
      if (group.shown) {
        if (!anchor) {
          anchor = document.createElement('div');
          anchor.className = 'sh-anchor';
          anchor.id = link.dataset.section;
        }
        frame.parentElement.appendChild(anchor);
        anchor.style.top = frame.offsetTop + group.top + 'px';
        kept.push(anchor);
      }
      if (searched) link.setAttribute('data-tally', group.shown + ' of ' + group.all); else link.removeAttribute('data-tally');
      link.toggleAttribute('data-dim', !group.shown);
    });
    frame.parentElement.querySelectorAll('.sh-anchor').forEach(function (anchor) { if (kept.indexOf(anchor) < 0) anchor.remove(); });
    frame.dataset.placed = '1';
    if (pending && pending.key === frame.dataset.key) {
      go(frame, pending.name);
    } else if (settling && settling.frame === frame && Date.now() < settling.until) {
      // The thumbnails drawn after the scroll move the groups under it, which it follows until the reader scrolls
      var again = pill(settling.name);
      if (again && window.shGo) window.shGo(again.dataset.section, again.dataset.section, false);
    }
  }
  // A group reached from its pill or from its row of the tree: the frame opens it, and the page scrolls to it under the bar
  var pending = null;
  var settling = null;
  ['wheel', 'keydown', 'mousedown', 'touchstart'].forEach(function (name) {
    document.addEventListener(name, function () { settling = null; }, true);
  });
  function go(frame, name) {
    pending = null;
    settling = { frame: frame, name: name, until: Date.now() + 2000 };
    tell(frame, { uspecsuiOpen: name });
    var link = pill(name);
    if (link && window.shGo) window.shGo(link.dataset.section, link.dataset.section, false);
  }
  window.shReachGroup = function (key, name) {
    pending = { key: key, name: name };
    var tries = 0;
    (function attempt() {
      if (!pending || pending.key !== key) return;
      var frame = Array.prototype.find.call(frames(), function (one) { return one.dataset.key === key; });
      if (!frame) {
        if (tries++ < 40) setTimeout(attempt, 100);
        return;
      }
      // A frame not yet drawn is drawn as it comes into view, and tells where its groups are
      if (frame.dataset.placed) go(frame, name); else frame.scrollIntoView({ block: 'start' });
    })();
  };
  watch();
})();"#;

/// The script of the frame, its data put in, the cards and the drawings their thumbnails are taken from: it draws the
/// drawings out of sight and a card each, its thumbnail the element as its place writes it, or a copy of the first of its tag that the
/// scripts of its drawing draw, as wide as it is there, in the face, the colours, and the ground around it there; it shrinks each into
/// its box, whole and centred down to half its size, at half its size from the top left and cut below that; it narrows the cards to
/// those that hold the text searched and marks it; it refits them as the frame changes its width, and tells the page its height and the
/// card picked: a click once the time of a double click, that of Windows by default, has passed with no second, as the page it opens
/// takes the frame away; a double click, at once, the click before it dropped; or a click with Ctrl, at once.
pub(super) const CARDS_FRAME_SCRIPT: &str = r#"(function () {
  var data = __DATA__;
  var least = 0.5;
  var query = '';
  var hosts = document.getElementById('sh-hosts');
  var body = document.querySelector('.sh-body');
  // The groups folded, by name, as the page remembers them for the design system
  var folded = [];
  data.hosts.forEach(function (html) {
    var host = document.createElement('div');
    host.innerHTML = html;
    hosts.appendChild(host);
  });
  function escape(text) {
    return text.replace(/[&<>"]/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]; });
  }
  // The text with the first match marked, found in its lower case, which may be longer than the text, and mapped back a character at a time
  function marked(text) {
    if (!query) return escape(text);
    var lower = '', starts = [], ends = [];
    for (var at = 0; at < text.length;) {
      var one = String.fromCodePoint(text.codePointAt(at));
      var low = one.toLowerCase();
      for (var unit = 0; unit < low.length; unit++) {
        starts.push(at);
        ends.push(at + one.length);
      }
      lower += low;
      at += one.length;
    }
    var found = lower.indexOf(query);
    if (found < 0) return escape(text);
    var from = starts[found], to = ends[found + query.length - 1];
    return escape(text.slice(0, from)) + '<mark>' + escape(text.slice(from, to)) + '</mark>' + escape(text.slice(to));
  }
  // A thumbnail of a section Components drawn in a drawing is no place of its component
  function inSection(element) {
    for (var up = element.parentElement; up; up = up.parentElement) {
      if (data.sections.indexOf(up.localName) >= 0) return true;
    }
    return false;
  }
  // Where a thumbnail is in its drawing, or, drawn inside another component that draws it there or not, in those of its next places
  function placed(card) {
    if (card.host == null || !card.find) return null;
    var tried = [card.host].concat(card.html ? [] : card.more);
    for (var one = 0; one < tried.length; one++) {
      var host = hosts.children[tried[one]];
      var all = host ? host.querySelectorAll(card.find) : [];
      for (var at = 0; at < all.length; at++) {
        if (!inSection(all[at])) return all[at];
      }
    }
    return null;
  }
  function around(element, stage) {
    var parent = element.parentElement || element;
    var style = getComputedStyle(parent);
    ['fontFamily', 'fontSize', 'fontWeight', 'lineHeight', 'letterSpacing', 'color'].forEach(function (name) { stage.style[name] = style[name]; });
    var ground = parent;
    while (ground && ground !== hosts && /^(transparent|rgba\(0, 0, 0, 0\))$/.test(getComputedStyle(ground).backgroundColor)) ground = ground.parentElement;
    stage.style.backgroundColor = ground && ground !== hosts ? getComputedStyle(ground).backgroundColor : '';
  }
  var DOUBLE = 500;
  var held = null;
  function pick(card, clicks, ctrl) {
    parent.postMessage({ uspecsuiPick: true, page: card.page, clicks: clicks, ctrl: ctrl }, '*');
  }
  data.cards.forEach(function (card) {
    var node = document.createElement('div');
    node.className = 'sh-card';
    node.title = 'A click opens the page of ' + card.name + ', a double click in a regular tab';
    var box = document.createElement('div');
    box.className = 'sh-thumb';
    if (card.kind === 'drawn') {
      var stage = document.createElement('div');
      stage.className = 'sh-stage';
      if (card.profile) stage.setAttribute('data-profile', card.profile);
      if (card.html) stage.innerHTML = card.html;
      box.appendChild(stage);
      card.stage = stage;
    } else {
      var none = document.createElement('span');
      none.className = 'sh-none';
      none.textContent = card.kind === 'window' ? 'Drawn in a window of its own' : 'No interaction context uses it';
      box.appendChild(none);
    }
    var meta = document.createElement('div');
    meta.className = 'sh-meta';
    meta.innerHTML = '<p class="sh-name"><b></b><code></code></p><p class="sh-what"></p>' + (card.when ? '<p class="sh-when"><b>When</b> <span></span></p>' : '') + (card.used ? '<div class="sh-used">' + escape(card.used) + '</div>' : '');
    node.appendChild(box);
    node.appendChild(meta);
    node.addEventListener('click', function (event) {
      clearTimeout(held);
      if (event.ctrlKey || event.metaKey) {
        pick(card, 1, true);
      } else if (event.detail < 2) {
        held = setTimeout(function () { pick(card, 1, false); }, DOUBLE);
      }
    });
    node.addEventListener('dblclick', function (event) {
      clearTimeout(held);
      if (!event.ctrlKey && !event.metaKey) pick(card, 2, false);
    });
    card.node = node;
    card.box = box;
  });
  // The cards under the groups of the index of components/, when it has some: a chip per group of the first level, then each group, in
  // the order of the index, its heading, which folds it, with its count, its own cards, and those of each group within it under a heading
  // of their own; those in no group last, under Ungrouped. With no group, one grid by name
  // The twisty of a section of the page, open or folded, as the icons of uspecsui draw it
  var TWISTY = { open: '<svg viewBox="0 0 16 16"><path d="M4 6l4 4 4-4"/></svg>', folded: '<svg viewBox="0 0 16 16"><path d="M6 4l4 4-4 4"/></svg>' };
  var grouped = data.cards.some(function (card) { return card.group.length > 0; });
  var tops = [];
  function grid(cards) {
    var one = document.createElement('div');
    one.className = 'sh-cards';
    cards.forEach(function (card) { one.appendChild(card.node); });
    return one;
  }
  if (!grouped) {
    body.appendChild(grid(data.cards));
  } else {
    var named = {};
    data.cards.forEach(function (card) {
      var loose = !card.group.length;
      var name = loose ? 'Ungrouped' : card.group[0];
      var sub = card.group.slice(1).join(' › ');
      var id = (loose ? '-' : '+') + name;
      var top = named[id] || (named[id] = { name: name, loose: loose, order: Infinity, subs: {}, cards: [] });
      top.order = Math.min(top.order, card.order);
      top.cards.push(card);
      var within = top.subs[sub] || (top.subs[sub] = { name: sub, order: Infinity, cards: [] });
      within.order = Math.min(within.order, card.order);
      within.cards.push(card);
    });
    tops = Object.keys(named).map(function (name) { return named[name]; });
    tops.sort(function (a, b) { return a.loose - b.loose || a.order - b.order; });
    tops.forEach(function (top) {
      var node = document.createElement('div');
      node.className = 'sh-group';
      var head = document.createElement('div');
      head.className = 'sh-ghead';
      head.title = 'A click folds the group, or opens it';
      head.innerHTML = '<span class="sh-tw"></span><h2>' + escape(top.name) + '</h2><span class="sh-count"></span>';
      head.addEventListener('click', function () { fold(top); });
      node.appendChild(head);
      var subs = Object.keys(top.subs).map(function (name) { return top.subs[name]; });
      subs.sort(function (a, b) { return (a.name !== '') - (b.name !== '') || a.order - b.order; });
      subs.forEach(function (sub) {
        if (!sub.name) {
          node.appendChild(grid(sub.cards));
          return;
        }
        var part = document.createElement('div');
        part.className = 'sh-sub';
        part.innerHTML = '<div class="sh-gsub"><span>' + escape(sub.name) + '</span><span class="sh-n"></span></div>';
        part.appendChild(grid(sub.cards));
        node.appendChild(part);
        sub.node = part;
      });
      top.subs = subs;
      top.node = node;
      body.appendChild(node);
    });
  }
  function counted(cards, all) { return query ? cards + ' of ' + all : String(all); }
  // The groups as the search and the folds leave them: a group with no match left out, and its pill in the bar of the page dimmed; one
  // folded shown open while a search holds a match in it
  function groups() {
    tops.forEach(function (top) {
      var shown = top.cards.filter(function (card) { return !card.node.hidden; }).length;
      var closed = !query && folded.indexOf(top.name) >= 0;
      top.shown = shown;
      top.node.hidden = !shown;
      top.node.classList.toggle('sh-closed', closed);
      top.node.querySelector('.sh-ghead .sh-tw').innerHTML = closed ? TWISTY.folded : TWISTY.open;
      top.node.querySelector('.sh-ghead .sh-count').textContent = counted(shown, top.cards.length);
      top.subs.forEach(function (sub) {
        if (!sub.node) return;
        var hits = sub.cards.filter(function (card) { return !card.node.hidden; }).length;
        sub.node.hidden = !hits;
        sub.node.querySelector('.sh-n').textContent = counted(hits, sub.cards.length);
      });
    });
  }
  // A heading does nothing while the search holds a text, so that a group folded folds again once it is cleared
  function fold(top) {
    if (query) return;
    var at = folded.indexOf(top.name);
    if (at >= 0) folded.splice(at, 1); else folded.push(top.name);
    parent.postMessage({ uspecsuiCards: true, folded: folded.slice() }, '*');
    groups();
    requestAnimationFrame(refit);
  }
  // A pill of the bar of the page, or a group row of the tree, opens its group, which the page then scrolls to; during a search it
  // stays as it is, so that a group folded folds again once the search is cleared
  function open(name) {
    var at = query ? -1 : folded.indexOf(name);
    if (at >= 0) {
      folded.splice(at, 1);
      parent.postMessage({ uspecsuiCards: true, folded: folded.slice() }, '*');
    }
    groups();
    refit();
  }
  function fit(card) {
    var box = card.box, stage = card.stage;
    if (!stage || card.node.hidden || !box.clientWidth) return;
    var width = stage.offsetWidth, height = stage.offsetHeight || 1;
    if (!width) return;
    var pad = parseFloat(getComputedStyle(box).paddingLeft) || 0;
    var scale = Math.min((box.clientWidth - 2 * pad) / width, (box.clientHeight - 2 * pad) / height, 1);
    var cut = scale < least;
    scale = Math.max(scale, least);
    var x = cut ? pad : (box.clientWidth - width * scale) / 2;
    var y = Math.max((box.clientHeight - height * scale) / 2, pad);
    stage.style.transform = 'translate(' + x + 'px, ' + y + 'px) scale(' + scale + ')';
  }
  function tell() {
    var placed = tops.filter(function (top) { return !top.loose; }).map(function (top) { return { name: top.name, top: top.node.offsetTop, shown: top.shown || 0, all: top.cards.length }; });
    parent.postMessage({ uspecsuiCards: true, height: Math.ceil(body.getBoundingClientRect().height), groups: placed, searched: !!query }, '*');
  }
  function refit() {
    data.cards.forEach(fit);
    tell();
  }
  function draw() {
    data.cards.forEach(function (card) {
      if (!card.stage) return;
      var where = placed(card);
      if (!card.html && where && !card.stage.firstElementChild) card.stage.appendChild(where.cloneNode(true));
      var drawn = card.stage.firstElementChild;
      if (!drawn) return;
      var width = where ? Math.ceil(where.getBoundingClientRect().width) + 1 : card.width || 0;
      if (width > 1) drawn.style.width = width + 'px';
      if (where) around(where, card.stage);
    });
    refit();
  }
  function filter() {
    data.cards.forEach(function (card) {
      var hit = !query || [card.name, card.title, card.tag, card.description, card.when].some(function (text) { return text.toLowerCase().indexOf(query) >= 0; });
      card.node.hidden = !hit;
      card.node.querySelector('.sh-name b').innerHTML = marked(card.name);
      card.node.querySelector('.sh-name code').innerHTML = marked(card.tag);
      card.node.querySelector('.sh-what').innerHTML = marked(card.clause);
      if (card.when) card.node.querySelector('.sh-when span').innerHTML = marked(card.when);
    });
    groups();
    requestAnimationFrame(refit);
  }
  window.addEventListener('message', function (event) {
    var told = event.data || {};
    if (told.uspecsuiTokens) {
      Object.keys(told.uspecsuiTokens).forEach(function (name) { document.documentElement.style.setProperty('--sh-' + name, told.uspecsuiTokens[name]); });
      requestAnimationFrame(refit);
    }
    if (Array.isArray(told.uspecsuiFolded)) {
      folded = told.uspecsuiFolded.filter(function (name) { return typeof name === 'string'; });
      groups();
      requestAnimationFrame(refit);
    }
    if (typeof told.uspecsuiOpen === 'string') open(told.uspecsuiOpen);
    if (typeof told.uspecsuiQuery === 'string') {
      query = told.uspecsuiQuery.trim().toLowerCase();
      filter();
    }
  });
  // Ready first, so that the folds the page keeps reach the frame before a group that the page asks for is opened
  parent.postMessage({ uspecsuiCards: true, ready: true }, '*');
  // The reader scrolling or pressing a key over the cards, which the page cannot see, ends its following of a group
  ['wheel', 'keydown', 'mousedown', 'touchstart'].forEach(function (name) {
    document.addEventListener(name, function () { parent.postMessage({ uspecsuiCards: true, input: true }, '*'); }, true);
  });
  filter();
  new ResizeObserver(refit).observe(body);
  window.addEventListener('load', draw);
  setTimeout(draw, 250);
  setTimeout(draw, 1000);
  draw();
})();"#;
