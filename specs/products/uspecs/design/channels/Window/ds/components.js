// Written by `uspecs.py fix` from the parts in `components/`, `_shared` first, then each component by its name; edit the parts, never this file
(function () {
// --- components/_shared.js
// What the components of the window of uspecsui share: the icons and the helpers they draw with; each draws itself from its attributes, with
// example content. Lists are written `a; b`, and the cells of a row `a | b`; in a cell, `[UC] UC-4` is the chip of an item, its kind tile
// and its ID, with `~partly` after it the sign of how far it is implemented, `{UC-4}` a link, and `(approved)` a status. The frame moves what is inside it into its side
// bar, its editor, and its panel, by their tags, once the page is parsed.
var ICONS = {
  'spec-hub': '<path d="M8 2.2 14 5.2 8 8.2 2 5.2Z"/><path d="M2 8.2l6 3 6-3"/><path d="M2 11.2l6 3 6-3"/>',
  gear: '<path d="M6.45 3.51L6.88 1.65L9.12 1.65L9.55 3.51L10.08 3.73L11.70 2.72L13.28 4.30L12.27 5.92L12.49 6.45L14.35 6.88L14.35 9.12L12.49 9.55L12.27 10.08L13.28 11.70L11.70 13.28L10.08 12.27L9.55 12.49L9.12 14.35L6.88 14.35L6.45 12.49L5.92 12.27L4.30 13.28L2.72 11.70L3.73 10.08L3.51 9.55L1.65 9.12L1.65 6.88L3.51 6.45L3.73 5.92L2.72 4.30L4.30 2.72L5.92 3.73Z"/><circle cx="8" cy="8" r="2.2"/>',
  back: '<path d="M10 3.5 5.5 8l4.5 4.5"/>',
  forward: '<path d="M6 3.5 10.5 8 6 12.5"/>',
  twisty: '<path d="M6 4l4 4-4 4"/>',
  'twisty-open': '<path d="M4 6l4 4 4-4"/>',
  up: '<path d="M4 10l4-4 4 4"/>',
  down: '<path d="M4 6l4 4 4-4"/>',
  star: '<path d="M8 2.2l1.75 3.6 3.95.55-2.85 2.75.7 3.9L8 11.1 4.45 13l.7-3.9L2.3 6.35l3.95-.55Z"/>',
  'star-on': '<path d="M8 2.2l1.75 3.6 3.95.55-2.85 2.75.7 3.9L8 11.1 4.45 13l.7-3.9L2.3 6.35l3.95-.55Z" fill="currentColor"/>',
  close: '<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>',
  filter: '<path d="M2.5 3.5h11l-4.3 5v4.3l-2.4 1.2V8.5Z"/>',
  plus: '<path d="M8 3v10M3 8h10"/>',
  // Collapse all and Expand all, as VS Code has them in the title of a view: two boxes stacked, a minus on the front one, or a plus
  'collapse-all': '<path d="M4.5 4.5V3a1 1 0 0 1 1-1H13a1 1 0 0 1 1 1v7.5a1 1 0 0 1-1 1h-1.5"/><rect x="2" y="4.5" width="9.5" height="9.5" rx="1"/><path d="M4.5 9.25h4.5"/>',
  'expand-all': '<path d="M4.5 4.5V3a1 1 0 0 1 1-1H13a1 1 0 0 1 1 1v7.5a1 1 0 0 1-1 1h-1.5"/><rect x="2" y="4.5" width="9.5" height="9.5" rx="1"/><path d="M4.5 9.25h4.5M6.75 7v4.5"/>',
  folder: '<path d="M2 4.5a1 1 0 0 1 1-1h3l1.5 1.5H13a1 1 0 0 1 1 1V12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1Z"/>',
  repository: '<path d="M12.5 11.5H5A1.5 1.5 0 0 0 3.5 13V3.5A1.5 1.5 0 0 1 5 2h7.5v12H10"/><path d="M3.5 13A1.2 1.2 0 0 0 4.7 14H5.5"/><path d="M5.8 11.5v4l1.1-.9 1.1.9v-4"/>',
  file: '<path d="M4 2h5l3 3v8.5a.5.5 0 0 1-.5.5h-7a.5.5 0 0 1-.5-.5Z"/><path d="M9 2v3h3"/>',
  warning: '<path d="M8 2.5 14 13H2Z"/><path d="M8 6.5v3M8 11.2v.3"/>',
  // A caution, as GitHub marks its alert: an octagon with `!`, for an open question of high severity
  caution: '<path d="M5.5 2h5L14 5.5v5L10.5 14h-5L2 10.5v-5Z" style="stroke-linejoin:miter"/><path d="M8 5.2v3.6M8 10.9v.3"/>',
  popout: '<path d="M7 3.5H3.5a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1V9"/><path d="M9.5 2.5h4v4M13.5 2.5 8 8"/>',
  key: '<circle cx="5" cy="8" r="2.6"/><path d="M7.6 8h6.4"/><path d="M12 8v2.2"/><path d="M14 8v1.6"/>',
  info: '<circle cx="8" cy="8" r="6"/><path d="M8 7.3v4M8 4.8v.1"/>',
  check: '<path d="M3 8.5l3 3 7-7"/>',
  minimize: '<path d="M3.5 8h9"/>',
  maximize: '<rect x="3.5" y="3.5" width="9" height="9" rx=".5"/>',
  minus: '<path d="M3 8h10"/>',
  fit: '<path d="M2.5 6V3.5a1 1 0 0 1 1-1H6M10 2.5h2.5a1 1 0 0 1 1 1V6M13.5 10v2.5a1 1 0 0 1-1 1H10M6 13.5H3.5a1 1 0 0 1-1-1V10"/>'
};

function icon(name) {
  return '<svg class="i" viewBox="0 0 16 16" aria-hidden="true">' + (ICONS[name] || '') + '</svg>';
}

function escape(text) {
  return String(text || '').replace(/[&<>"]/g, function (c) {
    return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c];
  });
}

function list(text) {
  return String(text || '').split(';').map(function (item) { return item.trim(); }).filter(Boolean);
}

function rows(text) {
  return list(text).map(function (row) {
    return row.split('|').map(function (cell) { return cell.trim(); });
  });
}

// A cell: the chip of an item, `[UC] UC-4`, with how far it is implemented, `[UC] UC-4 ~partly`, its status, `(approved)`, or text with
// links, `{UC-4}`
function rich(text) {
  var chip = /^\[([A-Z]+)\]\s*(.+?)(?:\s+~(\w+))?$/.exec(text);
  if (chip) {
    return '<span class="chip"><win-kind-tile kind="' + escape(chip[1]) + '"></win-kind-tile><span>' + escape(chip[2]) + '</span></span>' +
      (chip[3] ? '<win-progress-sign state="' + escape(chip[3]) + '"></win-progress-sign>' : '');
  }
  var status = /^\((\w+)\)$/.exec(text);
  if (status) {
    return '<win-status-badge status="' + escape(status[1]) + '"></win-status-badge>';
  }
  return escape(text).replace(/\{([^}]+)\}/g, '<span class="ref">$1</span>');
}

function whenParsed(callback) {
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', callback);
  } else {
    callback();
  }
}

// The class of a custom element that draws itself once, when it is first connected; the frame moves it, which connects it again
function component(draw) {
  return class extends HTMLElement {
    connectedCallback() {
      if (this.dataset.drawn) {
        return;
      }
      this.dataset.drawn = 'true';
      draw(this);
    }
  };
}

function attribute(element, name, fallback) {
  var value = element.getAttribute(name);
  return value === null ? (fallback || '') : value;
}

function section(title, count, body) {
  return '<h2>' + escape(title) + (count === '' ? '' : ' <span class="count">' + escape(count) + '</span>') + '</h2>' + body;
}

function table(head, cells) {
  return '<table>' + (head.length ? '<tr>' + head.map(function (name) { return '<th>' + escape(name) + '</th>'; }).join('') + '</tr>' : '') +
    cells.map(function (row) {
      return '<tr>' + row.map(function (cell) { return '<td>' + rich(cell) + '</td>'; }).join('') + '</tr>';
    }).join('') + '</table>';
}

function segment(names, on) {
  return '<span class="seg">' + names.map(function (name) {
    return '<span class="' + (name === on ? 'on' : '') + '">' + escape(name) + '</span>';
  }).join('') + '</span>';
}

// A text of a step: `{UC-4}` a link, a word in backticks code, and `// TODO(Maxim):` the mark of an open question of before 0.35
function prose(text) {
  var at = text.indexOf('// TODO');
  var html = escape(at < 0 ? text : text.slice(0, at)).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\{([^}]+)\}/g, '<span class="ref">$1</span>');
  if (at < 0) {
    return html;
  }
  var mark = /^(\/\/ TODO(?:\([^)]*\))?:?)\s*([\s\S]*)$/.exec(text.slice(at));
  return html + '<span class="todo">' + escape(mark[1]) + '</span> ' + prose(mark[2]);
}

// The HTML of an open question, `qid | severity | kind | owner | question | quotes | problem | readings | proposed`, its lists `/` between
// their entries; or of a decision, `qid | decided-by | decided-on | question | decision`
function openQuestion(cells, focus) {
  var entries = function (value) { return (value || '').split('/').map(function (entry) { return entry.trim(); }).filter(Boolean).join('; '); };
  var names = ['qid', 'severity', 'kind', 'owner', 'question', 'quotes', 'problem', 'readings', 'proposed'];
  return '<win-open-question' + (focus ? ' focus' : '') + names.map(function (name, index) {
    var value = name === 'quotes' || name === 'readings' ? entries(cells[index]) : cells[index];
    return value ? ' ' + name + '="' + escape(value) + '"' : '';
  }).join('') + '></win-open-question>';
}

function openDecision(cells) {
  var names = ['qid', 'decided-by', 'decided-on', 'question', 'decision'];
  return '<win-open-question decided' + names.map(function (name, index) {
    return cells[index] ? ' ' + name + '="' + escape(cells[index]) + '"' : '';
  }).join('') + '></win-open-question>';
}

// The page of the editor that holds an element, which scrolls, or the document, for an element drawn alone
function scroller(element) {
  return element.closest('.page') || document.scrollingElement;
}

// Zooms and moves the `svg` in a view, the same for every diagram: `home` gives where it is when it is fit; on a page, `page`, the wheel
// zooms it with Ctrl alone, as without it the page scrolls; a drag moves it. Gives its `fit`, and its `zoom`, by a factor
function zoomable(view, home, page) {
  var at = { scale: 1, x: 0, y: 0 }, from = null;
  function place() {
    var svg = view.querySelector('svg');
    if (svg) {
      svg.style.transform = 'translate(' + at.x + 'px, ' + at.y + 'px) scale(' + at.scale + ')';
    }
  }
  function fit() {
    at = home() || at;
    place();
  }
  function zoom(by, x, y) {
    var svg = view.querySelector('svg');
    if (!svg) {
      return;
    }
    var room = view.getBoundingClientRect(), box = svg.getBoundingClientRect();
    if (x === undefined) {
      x = room.left + room.width / 2;
      y = room.top + room.height / 2;
    }
    var scale = Math.min(10, Math.max(0.1, at.scale * by)), ratio = 1 - scale / at.scale;
    at = { scale: scale, x: at.x + (x - box.left) * ratio, y: at.y + (y - box.top) * ratio };
    place();
  }
  view.addEventListener('wheel', function (event) {
    if (!page || event.ctrlKey || event.metaKey) {
      event.preventDefault();
      zoom(Math.exp(-event.deltaY * 0.0015), event.clientX, event.clientY);
    }
  }, { passive: false });
  view.addEventListener('pointerdown', function (event) {
    from = { px: event.clientX, py: event.clientY, x: at.x, y: at.y };
    view.setPointerCapture(event.pointerId);
  });
  view.addEventListener('pointermove', function (event) {
    if (from) {
      at = { scale: at.scale, x: from.x + event.clientX - from.px, y: from.y + event.clientY - from.py };
      place();
    }
  });
  view.addEventListener('pointerup', function () { from = null; });
  return { fit: fit, zoom: zoom };
}

// Where an element is in the page that scrolls, from its top, in the pixels of the page: the viewer of the anatomy may zoom the drawing out
// to fit, which the box of an element on the screen has, and the scroll of the page has not
function within(page, target) {
  var zoom = page.offsetHeight ? page.getBoundingClientRect().height / page.offsetHeight : 1;
  var top = page === document.scrollingElement ? 0 : page.getBoundingClientRect().top;
  return (target.getBoundingClientRect().top - top) / (zoom || 1);
}

// The bottom of the bar of the sections, as it stays over the page, from the top of the page: the bar sticks inside the padding of the
// page, so that its top, which takes that padding back, counts from there
function under(page) {
  var bar = page.querySelector('win-page-sections');
  return bar ? bar.offsetHeight + (parseFloat(getComputedStyle(bar).top) || 0) + (parseFloat(getComputedStyle(page).paddingTop) || 0) : 0;
}

// Scroll the page to a target, under the bar of the sections, and mark the target for a moment, its ring fading as the style says
function go(element, target) {
  var page = scroller(element);
  page.scrollTo({ top: within(page, target) + page.scrollTop - under(page) - 12, behavior: 'smooth' });
  target.classList.add('flash');
  setTimeout(function () {
    target.classList.remove('flash');
  }, 700);
}

// Fold a section or a path, or unfold it, its twisty turned by the style and its state told to a reader
function fold(element, folded) {
  element.toggleAttribute('collapsed', folded);
  var twisty = element.querySelector(':scope > .head .tw');
  if (twisty) {
    twisty.setAttribute('aria-expanded', String(!folded));
  }
}

// The ER diagram of a model, which its window, `win-er-diagram`, and its preview on the page, `win-er-preview`, share: `entities`,
// `Order; menu/Article`, one of another model with its Context before it, and `links`, `from | to | fields | one`, with how many a link has
// at its end, `one`, `opt`, `many`, or `some`; `filter`, the text that its filter starts with. Mermaid draws it in the app; here it is laid
// out in columns, an entity after those that link it
var ER = { height: 34, gap: 18, column: 190, pad: 8 };

function erGraph(element) {
  return {
    boxes: list(attribute(element, 'entities')),
    links: rows(attribute(element, 'links')).map(function (cells) {
      return { from: cells[0], to: cells[1], label: cells[2] || '', many: cells[3] || 'one' };
    })
  };
}

// What a filter keeps: the entities whose name holds the text, case aside, or is the text in quotes, and those that they link or that
// link them, with the lines between a match and these
function erNarrowed(graph, typed) {
  var text = typed.trim().toLowerCase();
  if (!text) {
    return { hits: [], boxes: graph.boxes, links: graph.links };
  }
  var quoted = /^"([^"]*)"?$/.exec(text);
  if (quoted && !quoted[1]) {
    return { hits: [], boxes: graph.boxes, links: graph.links };
  }
  var hits = graph.boxes.filter(function (name) {
    var lower = name.toLowerCase();
    return quoted ? lower === quoted[1] || lower.split('/').pop() === quoted[1] : lower.indexOf(text) >= 0;
  });
  var links = graph.links.filter(function (link) { return hits.indexOf(link.from) >= 0 || hits.indexOf(link.to) >= 0; });
  return {
    hits: hits,
    links: links,
    boxes: graph.boxes.filter(function (name) {
      return hits.indexOf(name) >= 0 || links.some(function (link) { return link.from === name || link.to === name; });
    })
  };
}

// The end of a line, how many it links, drawn to the left of the box that it reaches
var ER_ENDS = {
  one: '<path d="M-6-5V5M-10-5V5"/>',
  opt: '<path d="M-6-5V5"/><circle cx="-13" cy="0" r="3.5"/>',
  many: '<path d="M-9 0 0-5M-9 0 0 5"/><circle cx="-13" cy="0" r="3.5"/>',
  some: '<path d="M-9 0 0-5M-9 0 0 5M-12-5V5"/>'
};

// The place of a label on its line, its middle, or the nearest place to it that no label before it takes
function erLabel(x1, y1, x2, y2, width, taken) {
  var spots = [0.5, 0.4, 0.6, 0.3, 0.7, 0.22, 0.78].map(function (t) {
    return { x: x1 + (x2 - x1) * (1.5 * t * (1 - t) + t * t * t), y: y1 + (y2 - y1) * t * t * (3 - 2 * t), width: width };
  });
  var free = spots.find(function (spot) {
    return !taken.some(function (other) { return Math.abs(other.y - spot.y) < 12 && Math.abs(other.x - spot.x) < (other.width + width) / 2 + 4; });
  }) || spots[0];
  taken.push(free);
  return free;
}

// The boxes in columns, each after every box that links it, and the lines between them
function erSvg(kept) {
  var column = {};
  kept.boxes.forEach(function (name) { column[name] = 0; });
  kept.boxes.forEach(function () {
    kept.links.forEach(function (link) {
      if (link.from !== link.to) {
        column[link.to] = Math.min(Math.max(column[link.to], column[link.from] + 1), kept.boxes.length);
      }
    });
  });
  var columns = [];
  kept.boxes.forEach(function (name) { (columns[column[name]] = columns[column[name]] || []).push(name); });
  var place = {}, x = ER.pad, height = 0;
  var most = Math.max.apply(null, columns.map(function (names) { return (names || []).length; }));
  columns.forEach(function (names) {
    var width = Math.max.apply(null, (names || ['']).map(function (name) { return name.length * 7 + 28; }));
    (names || []).forEach(function (name, at) {
      var y = ER.pad + (at + (most - names.length) / 2) * (ER.height + ER.gap);
      place[name] = { x: x, y: y, width: width };
      height = Math.max(height, y + ER.height + ER.pad);
    });
    x += width + ER.column;
  });
  var width = x - ER.column + ER.pad;
  var taken = [];
  var lines = kept.links.map(function (link) {
    var from = place[link.from], to = place[link.to];
    var x1 = from.x + from.width, y1 = from.y + ER.height / 2, x2 = to.x, y2 = to.y + ER.height / 2, bend = (x2 - x1) / 2;
    var label = erLabel(x1, y1, x2, y2, link.label.length * 6, taken);
    return '<path class="line" d="M' + x1 + ' ' + y1 + 'C' + (x1 + bend) + ' ' + y1 + ' ' + (x2 - bend) + ' ' + y2 + ' ' + x2 + ' ' + y2 + '"/>' +
      '<g class="end" transform="translate(' + x1 + ' ' + y1 + ') scale(-1 1)">' + ER_ENDS.many + '</g>' +
      '<g class="end" transform="translate(' + x2 + ' ' + y2 + ')">' + (ER_ENDS[link.many] || ER_ENDS.one) + '</g>' +
      '<text class="label" x="' + label.x + '" y="' + (label.y + 3) + '">' + escape(link.label) + '</text>';
  }).join('');
  var boxes = kept.boxes.map(function (name) {
    var at = place[name];
    return '<g class="entity' + (name.indexOf('/') >= 0 ? ' other' : '') + (kept.hits.indexOf(name) >= 0 ? ' hit' : '') + '"><rect x="' + at.x + '" y="' + at.y + '" width="' + at.width + '" height="' + ER.height +
      '" rx="3"/><text x="' + (at.x + at.width / 2) + '" y="' + (at.y + ER.height / 2 + 4) + '">' + escape(name) + '</text></g>';
  }).join('');
  return '<svg class="er" viewBox="0 0 ' + width + ' ' + height + '" width="' + width + '" height="' + height + '" role="img" aria-label="ER diagram">' + lines + boxes + '</svg>';
}

// The filter, the same in the preview and in the window, and its counts
function erFilter(element) {
  var typed = attribute(element, 'filter');
  return '<label class="box">' + icon('filter') + '<input type="text" spellcheck="false" value="' + escape(typed) + '" placeholder="Filter entities, &quot;Name&quot; for one alone" aria-label="Filter entities">' +
    '<span class="clear" role="button" title="Clear">' + icon('close') + '</span></label><span class="counts"></span>';
}

// Draws what the filter keeps into the view, now and as one types; `after` is told once it is drawn
function erShow(element, after) {
  var graph = erGraph(element), input = element.querySelector('input'), view = element.querySelector('.view');
  function show() {
    var kept = erNarrowed(graph, input.value), on = input.value.trim() !== '';
    element.querySelector('.box').classList.toggle('on', on);
    element.querySelector('.counts').textContent = (on ? kept.boxes.length + ' of ' : '') + graph.boxes.length + ' entities · ' + (on ? kept.links.length + ' of ' : '') + graph.links.length + ' links';
    view.innerHTML = kept.boxes.length ? erSvg(kept) : '<p class="none">No entity matches ' + escape(input.value.trim()) + '</p>';
    if (after) {
      after();
    }
  }
  function clear() {
    input.value = '';
    show();
  }
  input.addEventListener('input', show);
  input.addEventListener('keydown', function (event) {
    if (event.key === 'Escape') {
      clear();
    }
  });
  element.querySelector('.clear').addEventListener('click', clear);
  show();
}

// --- components/ContextMenu.js
// The menu of a right click: its `items`, separated by `;`, over the panel
customElements.define('win-context-menu', component(function (element) {
  element.innerHTML = attribute(element, 'items').split(';').map(function (item) {
    return '<div class="item">' + escape(item.trim()) + '</div>';
  }).join('');
}));

// --- components/ContradictsSign.js
// An item that states a contradiction with a source: not equal, its tooltip the sources, `of`, e.g. `PRD R-QR-9`
customElements.define('win-contradicts-sign', component(function (element) {
  var tip = 'contradicts ' + (attribute(element, 'of') || 'a source');
  element.setAttribute('role', 'img');
  element.setAttribute('title', tip);
  element.setAttribute('aria-label', tip);
  element.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 6h10M3 10h10M11 2.8 5 13.2"/></svg>';
}));

// --- components/DesignComponents.js
// The components of a design system, the section Components of its page: a search box, live, which starts with the text of `search`,
// and a card per component, `cards`, a row each, `name | title | tag | clause | when | used | thumb`: `when` when to choose it, shown
// after the label When, none when empty, `used` how many interaction contexts
// place it directly, `used by 4`, `inside other components`, or empty, no line; `thumb` `drawn`, its thumbnail the next child of the element, the component as an
// interaction context places it, with `drawn 720` the width in pixels that its place gives it, `window`, a component that draws only in a
// window of its own, `none`, one that nothing places, or `empty`, a box left empty, as the card of this component
// has, which draws no thumbnail of itself. A thumbnail is shrunk to fit its box, and centred, but never below half its size:
// a wider one shows its left part, cut at the edge of the box. The search narrows the cards to those whose name, title, tag, clause,
// which stands for the description here, or `when` holds its text, case aside, and marks it; the count of the section that holds it then reads
// `3 of 40`. A click on a card opens the page of its component, which the app does; the drawing only says so in its tooltip.
// With `groups`, a row per group, `name | card, card`, a group within another named after it with ` › `, the cards show under them, in
// their order: each group of the first level a section of the page, `win-page-section`, its twisty, its name in capitals, and its count,
// which the bar of the sections of the page, `win-page-sections`, goes to and marks, a pill per group; the cards of a group within it
// under a smaller heading, and those in no group last, under Ungrouped, which has no pill; `folded` names the groups folded. A click on
// the head of a group folds it or opens it, and does nothing while the search holds a text; while the search holds a text, a group with
// no match is left out, its pill dimmed, the counts read `3 of 9`, and a folded group that holds a match shows open, folded again once
// the search is cleared
var THUMB = { least: 0.5 };

// The text with the first match of what is searched marked, escaped
function designMarked(text, query) {
  var at = query ? text.toLowerCase().indexOf(query) : -1;
  if (at < 0) {
    return escape(text);
  }
  return escape(text.slice(0, at)) + '<mark>' + escape(text.slice(at, at + query.length)) + '</mark>' + escape(text.slice(at + query.length));
}

// Shrinks a thumbnail into its box, inside the padding of the box: whole and centred when half its size or more fits, else at half its
// size from the top left, cut
function designFit(card) {
  var box = card.querySelector('.thumb');
  var stage = card.querySelector('.stage');
  // A drawing that is hidden has no size yet: it is fitted when it shows, by the observer
  if (!stage || !box.clientWidth || !stage.scrollWidth) {
    return;
  }
  var pad = parseFloat(getComputedStyle(box).paddingLeft) || 0;
  var width = stage.scrollWidth, height = stage.scrollHeight || 1;
  var scale = Math.min((box.clientWidth - 2 * pad) / width, (box.clientHeight - 2 * pad) / height, 1);
  var cut = scale < THUMB.least;
  scale = Math.max(scale, THUMB.least);
  var x = cut ? pad : (box.clientWidth - width * scale) / 2;
  var y = Math.max((box.clientHeight - height * scale) / 2, pad);
  stage.style.transform = 'translate(' + x + 'px, ' + y + 'px) scale(' + scale + ')';
}

customElements.define('win-design-components', component(function (element) {
  whenParsed(function () {
    var thumbs = Array.prototype.slice.call(element.children);
    var cards = rows(attribute(element, 'cards')).map(function (cells) {
      var thumb = (cells[6] || 'none').split(/\s+/);
      return { name: cells[0] || '', title: cells[1] || '', tag: cells[2] || '', clause: cells[3] || '', when: cells[4] || '', used: cells[5] || '',
        kind: thumb[0], width: thumb[1], drawn: thumb[0] === 'drawn' ? thumbs.shift() : null };
    });
    // The count of the section that holds it, its parent: one drawn as a thumbnail inside another sets none
    var section = element.parentElement && element.parentElement.tagName === 'WIN-PAGE-SECTION' ? element.parentElement : null;
    var count = section ? section.querySelector(':scope > .head .count') : null;
    element.innerHTML = '<div class="search"><span class="box">' + icon('filter') +
      '<input placeholder="Search the components" aria-label="Search the components" value="' + escape(attribute(element, 'search')) + '"></span></div>' +
      '<div class="grid"></div><p class="empty" hidden></p>';
    if (!cards.length) {
      element.innerHTML = '<p class="empty">None.</p>';
      return;
    }
    var input = element.querySelector('input');
    var grid = element.querySelector('.grid');
    // The groups, in their order, each with the names of its cards, and those folded
    var groups = rows(attribute(element, 'groups')).map(function (cells) {
      var path = (cells[0] || '').split('\u203a').map(function (part) { return part.trim(); });
      return { top: path[0], sub: path.slice(1).join(' \u203a '), names: (cells[1] || '').split(',').map(function (name) { return name.trim(); }) };
    });
    var folded = attribute(element, 'folded').split(',').map(function (name) { return name.trim(); }).filter(Boolean);
    var tops = [];
    var holder = null;
    var empty = element.querySelector('.empty');
    cards.forEach(function (card) {
      var node = document.createElement('div');
      node.className = 'card';
      node.title = 'A click opens the page of ' + card.name + ', a double click in a tab of its own';
      var box = '<div class="thumb">' + (card.drawn ? '<div class="stage"></div>' : card.kind === 'empty' ? '' : '<span class="none">' +
        (card.kind === 'window' ? 'Drawn in a window of its own' : 'No interaction context uses it') + '</span>') + '</div>';
      node.innerHTML = box + '<div class="meta"><div class="name"><b></b><code></code></div><p class="what"></p>' + (card.when ? '<p class="when"><b>When</b> <span></span></p>' : '') + (card.used ? '<div class="used">' + escape(card.used) + '</div>' : '') + '</div>';
      if (card.drawn) {
        var stage = node.querySelector('.stage');
        if (card.width) {
          stage.style.width = card.width + 'px';
        }
        stage.appendChild(card.drawn);
      }
      card.node = node;
      grid.appendChild(node);
    });
    // The pill of a group in the bar of the sections of the page, `win-page-sections`, if the page has one
    function pill(name) {
      var bar = (element.closest('win-frame') || document).querySelector('win-page-sections');
      return bar ? Array.prototype.find.call(bar.querySelectorAll('a[data-section]'), function (link) { return link.getAttribute('data-section') === name; }) : null;
    }
    if (groups.length) {
      holder = document.createElement('div');
      holder.className = 'groups';
      var placed = [];
      // A group of the first level is a section of the page, `win-page-section`, its head, its twisty, its name in capitals, and its count,
      // which the bar of the page goes to and marks as it does any section
      // The cards in no group are a group of their own, apart from any group named Ungrouped
      function topOf(name, loose) {
        var top = tops.filter(function (one) { return one.name === name && !one.loose === !loose; })[0];
        if (top) {
          return top;
        }
        top = { name: name, loose: !!loose, cards: [], node: document.createElement('win-page-section') };
        top.node.setAttribute('heading', name);
        top.node.setAttribute('count', '0');
        if (folded.indexOf(name) >= 0) {
          top.node.setAttribute('collapsed', '');
        }
        holder.appendChild(top.node);
        tops.push(top);
        return top;
      }
      function gridOf(list) {
        var one = document.createElement('div');
        one.className = 'grid';
        list.forEach(function (card) { one.appendChild(card.node); });
        return one;
      }
      groups.forEach(function (group) {
        var top = topOf(group.top);
        var cardsOf = cards.filter(function (card) { return group.names.indexOf(card.name) >= 0 && placed.indexOf(card) < 0; });
        placed = placed.concat(cardsOf);
        top.cards = top.cards.concat(cardsOf);
        if (group.sub) {
          var part = document.createElement('div');
          part.className = 'sub';
          part.innerHTML = '<div class="gsub"><span>' + escape(group.sub) + '</span><span class="n"></span></div>';
          part.appendChild(gridOf(cardsOf));
          part.cards = cardsOf;
          (top.subs = top.subs || []).push(part);
          top.node.appendChild(part);
        } else {
          top.node.insertBefore(gridOf(cardsOf), top.node.querySelector('.sub'));
        }
      });
      var loose = cards.filter(function (card) { return placed.indexOf(card) < 0; });
      if (loose.length) {
        var rest = topOf('Ungrouped', true);
        rest.cards = loose;
        rest.node.appendChild(gridOf(loose));
      }
      tops.forEach(function (top) {
        // The head of a group does nothing while the search holds a text, so that a group folded folds again once it is cleared
        top.node.addEventListener('click', function (event) {
          if (input.value.trim() && event.target.closest('.head') && event.target.closest('win-page-section') === top.node) {
            event.stopPropagation();
          }
        }, true);
        // The groups folded, as the head, the bar, or Collapse all leaves them, while the search holds no text; what the search changes
        // agrees with them once it is cleared
        new MutationObserver(function () {
          if (input.value.trim()) {
            return;
          }
          var at = folded.indexOf(top.name);
          if (top.node.hasAttribute('collapsed') && at < 0) {
            folded.push(top.name);
          } else if (!top.node.hasAttribute('collapsed') && at >= 0) {
            folded.splice(at, 1);
          }
        }).observe(top.node, { attributes: true, attributeFilter: ['collapsed'] });
      });
      grid.replaceWith(holder);
    }
    function draw() {
      var query = input.value.trim().toLowerCase();
      element.querySelector('.box').classList.toggle('on', !!query);
      var shown = 0;
      cards.forEach(function (card) {
        var hit = !query || [card.name, card.title, card.tag, card.clause, card.when].some(function (text) { return text.toLowerCase().indexOf(query) >= 0; });
        card.node.hidden = !hit;
        shown += hit ? 1 : 0;
        card.node.querySelector('.name b').innerHTML = designMarked(card.name, query);
        card.node.querySelector('.name code').innerHTML = designMarked(card.tag, query);
        card.node.querySelector('.what').innerHTML = designMarked(card.clause, query);
        if (card.when) {
          card.node.querySelector('.when span').innerHTML = designMarked(card.when, query);
        }
      });
      if (count) {
        count.textContent = query ? shown + ' of ' + cards.length : String(cards.length);
      }
      tops.forEach(function (top) {
        var hits = top.cards.filter(function (card) { return !card.node.hidden; }).length;
        var told = query ? hits + ' of ' + top.cards.length : String(top.cards.length);
        top.node.hidden = !hits;
        top.node.toggleAttribute('collapsed', !query && folded.indexOf(top.name) >= 0);
        top.node.setAttribute('count', told);
        var head = top.node.querySelector(':scope > .head .count');
        if (head) {
          head.textContent = told;
        }
        var link = top.loose ? null : pill(top.name);
        if (link) {
          var tally = link.querySelector('.count');
          if (tally) {
            tally.textContent = told;
          }
          link.classList.toggle('dim', !hits);
        }
        (top.subs || []).forEach(function (part) {
          var inside = part.cards.filter(function (card) { return !card.node.hidden; }).length;
          part.hidden = !inside;
          part.querySelector('.n').textContent = query ? inside + ' of ' + part.cards.length : String(part.cards.length);
        });
      });
      (holder || grid).hidden = !shown;
      empty.hidden = !!shown;
      empty.textContent = 'No component holds \u201c' + input.value.trim() + '\u201d';
      requestAnimationFrame(function () { cards.forEach(function (card) { designFit(card.node); }); });
    }
    input.addEventListener('input', draw);
    draw();
    // Fitted again whenever the section shows or changes its width, e.g. a drawing switched to, or the window sized
    new ResizeObserver(function () { cards.forEach(function (card) { designFit(card.node); }); }).observe(element);
  });
}));

// --- components/Diagram.js
// A diagram of Mermaid, an example flow of three parts drawn as Mermaid draws it, with its tools on a hover, Zoom out, Zoom in, Fit, Expand, and Copy; with
// `expanded`, open over the frame, fit to it, its bar of Zoom out, Zoom in, Fit, Copy, and its close. Expand opens it, and its close,
// Escape, or a click outside closes it; it is zoomed and moved, in its place and expanded, as every diagram is
var diagrams = 0;
ICONS.expand = '<path d="M9.5 2.5h4v4M13.5 2.5 9 7M6.5 13.5h-4v-4M2.5 13.5 7 9"/>';
ICONS.copy = '<rect x="5.5" y="5.5" width="8" height="8" rx="1"/><path d="M10.5 5.5V3.5a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2"/>';

customElements.define('win-diagram', component(function (element) {
  var arrow = 'win-diagram-arrow-' + (++diagrams);
  var flow = '<svg class="flow" viewBox="0 0 320 220" width="320" height="220" aria-label="An example flow">' +
    '<defs><marker id="' + arrow + '" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">' +
    '<path d="M0 0 10 5 0 10Z" class="head"/></marker></defs>' +
    '<rect class="node" x="120" y="10" width="80" height="36"/><text x="160" y="33">Window</text>' +
    '<rect class="node" x="20" y="164" width="80" height="36"/><text x="60" y="187">Hub</text>' +
    '<rect class="node" x="220" y="164" width="80" height="36"/><text x="260" y="187">Menus</text>' +
    '<path class="edge" d="M140 46C110 90 70 120 62 162" marker-end="url(#' + arrow + ')"/>' +
    '<path class="edge" d="M180 46C210 90 250 120 258 162" marker-end="url(#' + arrow + ')"/>' +
    '<rect class="label" x="38" y="92" width="76" height="16"/><text class="small" x="76" y="104">the folder</text>' +
    '<rect class="label" x="206" y="92" width="76" height="16"/><text class="small" x="244" y="104">ContextMenu</text>' +
    '</svg>';
  function tool(name, title) {
    return '<button type="button" class="tool" data-act="' + name + '" title="' + title + '" aria-label="' + title + '">' + icon(name) + '</button>';
  }
  element.innerHTML = '<div class="drawn"><div class="stage">' + flow + '</div><div class="tools">' + tool('minus', 'Zoom out') + tool('plus', 'Zoom in') + tool('fit', 'Fit') + tool('expand', 'Expand') + tool('copy', 'Copy the source') + '</div></div>' +
    '<div class="overlay" hidden><div class="panel" role="dialog" aria-label="Diagram"><div class="bar">' +
    tool('minus', 'Zoom out (-)') + tool('plus', 'Zoom in (+)') + tool('fit', 'Fit (0)') + tool('copy', 'Copy the source') + tool('close', 'Close (Escape)') +
    '</div><div class="view">' + flow + '</div></div></div>';
  var overlay = element.querySelector('.overlay');
  var view = element.querySelector('.view');
  var expanded = zoomable(view, function () {
    var scale = Math.min((view.clientWidth - 48) / 320, (view.clientHeight - 48) / 220, 4);
    return { scale: scale, x: (view.clientWidth - 320 * scale) / 2, y: (view.clientHeight - 220 * scale) / 2 };
  });
  // In its place, fit is where the style puts it
  var placed = zoomable(element.querySelector('.stage'), function () { return { scale: 1, x: 0, y: 0 }; }, true);
  var fit = expanded.fit, zoom = expanded.zoom;
  // Over the frame that it is in, its box, as the app covers its own window; over the page with none
  function open() {
    var frame = element.closest('win-frame');
    overlay.hidden = false;
    if (frame) {
      // In the units of the box that holds the overlay, which a page that scales the frame scales too
      overlay.style.inset = 'auto';
      overlay.style.top = '0px';
      overlay.style.left = '0px';
      overlay.style.width = frame.offsetWidth + 'px';
      overlay.style.height = frame.offsetHeight + 'px';
      var origin = overlay.getBoundingClientRect();
      var scaled = origin.width / overlay.offsetWidth || 1;
      var box = frame.getBoundingClientRect();
      overlay.style.top = (box.top - origin.top) / scaled + 'px';
      overlay.style.left = (box.left - origin.left) / scaled + 'px';
    }
    fit();
  }
  function close() { overlay.hidden = true; }
  function act(event) {
    var it = event.target.closest('.tool');
    if (event.target === overlay) close();
    if (!it) return;
    var act = it.getAttribute('data-act');
    if (act === 'expand') open();
    if (act === 'close') close();
    var zoomed = it.closest('.drawn') ? placed : expanded;
    if (act === 'fit') zoomed.fit();
    if (act === 'plus') zoomed.zoom(1.25);
    if (act === 'minus') zoomed.zoom(1 / 1.25);
    if (act === 'copy') {
      it.innerHTML = icon('check');
      setTimeout(function () { it.innerHTML = icon('copy'); }, 1500);
    }
  }
  element.addEventListener('click', act);
  document.addEventListener('keydown', function (event) {
    if (overlay.hidden || event.ctrlKey || event.metaKey) return;
    if (event.key === 'Escape') close();
    if (event.key === '+' || event.key === '=') zoom(1.25);
    if (event.key === '-') zoom(1 / 1.25);
    if (event.key === '0') fit();
  });
  if (element.hasAttribute('expanded')) whenParsed(function () { setTimeout(open, 50); });
}));

// --- components/Drawing.js
// The drawing of an interaction context or a component: its named drawings or its places after the heading, the switches of the
// themes and the layouts, the zoom, the button of its anatomy, and with `map` the one of the navigation map; in a section, which draws the
// heading, these in a bar over the drawing; then the screen of the product in its frame, here a stand-in, and what it is drawn from
customElements.define('win-drawing', component(function (element) {
  var drawings = list(attribute(element, 'drawings'));
  var themes = list(attribute(element, 'themes'));
  var layouts = list(attribute(element, 'layouts'));
  var tools = (drawings.length > 1 ? segment(drawings, attribute(element, 'drawing', drawings[0])) : '') + '<span class="switches">' +
    (themes.length > 1 ? '<span class="switch">Theme' + segment(themes, attribute(element, 'theme', themes[0])) + '</span>' : '') +
    (layouts.length > 1 ? '<span class="switch">Layout' + segment(layouts, attribute(element, 'layout', layouts[0])) + '</span>' : '') +
    '<span class="switch">Zoom' + '<span class="seg"><span title="Zoom out">' + icon('minus') + '</span><span title="Its real size">' + escape(attribute(element, 'zoom', '100')) + '%</span><span title="Zoom in">' + icon('plus') + '</span><span class="on" title="Fit">' + icon('fit') + '</span></span>' + '</span>' +
    '<span class="btn">' + icon('popout') + 'Anatomy</span>' + (element.hasAttribute('map') ? '<span class="btn">' + icon('popout') + 'Navigation map</span>' : '') + '</span>';
  element.innerHTML = (element.closest('win-page-section') ? '<div class="bar">' + tools + '</div>' : '<h2>Drawing' + tools + '</h2>') +
    '<div class="frame"><div class="screen"><div class="nav"></div><div class="list"><i></i><i></i><i></i><i></i></div><div class="tiles"><i></i><i></i><i></i><i></i><i></i><i></i></div></div></div>' +
    '<p class="from">Drawn from ' + escape(attribute(element, 'from')) + '</p>';
}));

// --- components/ERDiagram.js
// The ER diagram of a model in a window of its own, over the frame: its title, named by `context`, its bar, the filter, its counts, Zoom
// out, Zoom in, and Fit, the diagram, and what its colours mean; `entities`, `links`, and `filter` as the shared helpers of the ER diagram
// read them; zoomed and moved as every diagram is
customElements.define('win-er-diagram', component(function (element) {
  var context = attribute(element, 'context');
  function tool(name, title) {
    return '<button type="button" class="tool" data-act="' + name + '" title="' + title + '" aria-label="' + title + '">' + icon(name) + '</button>';
  }
  element.innerHTML = '<div class="title"><span>' + escape(context) + ' · ER diagram · uspecsui</span>' + icon('minimize') + icon('maximize') + icon('close') + '</div>' +
    '<div class="bar">' + erFilter(element) + '<span class="tools">' + tool('minus', 'Zoom out (-)') + tool('plus', 'Zoom in (+)') + tool('fit', 'Fit (0)') + '</span></div>' +
    '<div class="view"></div>' +
    '<div class="foot"><span><i></i>' + escape(context) + '</span><span><i class="other"></i>another Context</span><span><i class="hit"></i>matches the filter</span></div>';
  var view = element.querySelector('.view');
  var zoomed = zoomable(view, function () {
    var svg = view.querySelector('svg');
    if (!svg || !view.clientWidth) {
      return null;
    }
    var width = Number(svg.getAttribute('width')), height = Number(svg.getAttribute('height'));
    var scale = Math.min(1.1, (view.clientWidth - 24) / width, (view.clientHeight - 24) / height);
    return { scale: scale, x: (view.clientWidth - width * scale) / 2, y: (view.clientHeight - height * scale) / 2 };
  });
  var fit = zoomed.fit;
  element.querySelector('.tools').addEventListener('click', function (event) {
    var pressed = event.target.closest('.tool');
    var act = pressed && pressed.getAttribute('data-act');
    if (act === 'fit') {
      fit();
    } else if (act) {
      zoomed.zoom(act === 'plus' ? 1.25 : 0.8);
    }
  });
  erShow(element, fit);
  // The frame that the window is over may be drawn after it, and the stage may show it later: fit once it has a size
  new ResizeObserver(fit).observe(view);
}));

// --- components/ERPreview.js
// The preview of the ER diagram of a model on its page: the filter, its counts, its zoom, and the button Open in a window, over the diagram,
// whole, or what the filter keeps. Its attributes are those of `win-er-diagram`, which draws it, its filter, and its counts. The button
// shows the window of the diagram in the frame, if it has one, with the filter of the preview
customElements.define('win-er-preview', component(function (element) {
  function tool(name, title) {
    return '<button type="button" class="tool" data-act="' + name + '" title="' + title + '" aria-label="' + title + '">' + icon(name) + '</button>';
  }
  element.innerHTML = '<div class="bar">' + erFilter(element) + '<span class="tools">' + tool('minus', 'Zoom out') + tool('plus', 'Zoom in') + tool('fit', 'Fit') + '</span><button type="button" class="open" title="Open the diagram in its window, with the same filter">' + icon('popout') + 'Open in a window</button></div>' +
    '<div class="view"></div>';
  // As high as the whole diagram, so that the page stays still while the filter narrows it
  var whole = /height="([\d.]+)"/.exec(erSvg(erNarrowed(erGraph(element), '')));
  element.querySelector('.view').style.setProperty('--whole', Math.min(420, whole ? Number(whole[1]) : 0) + 'px');
  // Fit is where the style puts the diagram
  var zoomed = zoomable(element.querySelector('.view'), function () { return { scale: 1, x: 0, y: 0 }; }, true);
  erShow(element, zoomed.fit);
  element.addEventListener('click', function (event) {
    var pressed = event.target.closest('.tool');
    var act = pressed && pressed.getAttribute('data-act');
    if (act === 'fit') {
      zoomed.fit();
    } else if (act) {
      zoomed.zoom(act === 'plus' ? 1.25 : 0.8);
    }
    if (!event.target.closest('.open')) {
      return;
    }
    var frame = element.closest('win-frame');
    var floating = frame && frame.querySelector('win-er-diagram');
    if (floating) {
      floating.hidden = false;
      var input = floating.querySelector('input');
      input.value = element.querySelector('input').value;
      input.dispatchEvent(new Event('input'));
    }
  });
}));

// --- components/EditorTabs.js
// The tabs of the editor, `kind | label`, the kind `folder` for a group and `repository` for a repository, a third cell `preview` for the preview tab, and the breadcrumbs
// under them
customElements.define('win-editor-tabs', component(function (element) {
  var active = attribute(element, 'active');
  element.innerHTML = '<div class="tabs">' + rows(attribute(element, 'tabs')).map(function (cells) {
    var on = cells[1] === active;
    var mark = cells[0] === 'folder' || cells[0] === 'repository' ? icon(cells[0]) : '<win-kind-tile kind="' + escape(cells[0]) + '"></win-kind-tile>';
    return '<span class="tab' + (on ? ' on' : '') + (cells[2] === 'preview' ? ' preview' : '') + '">' + mark + '<span>' +
      escape(cells[1]) + '</span>' + (on ? icon('close') : '') + '</span>';
  }).join('') + '</div><div class="crumbs">' + list(attribute(element, 'crumbs')).map(function (crumb, index, all) {
    return '<span' + (index === all.length - 1 ? ' class="last"' : '') + '>' + escape(crumb) + '</span>';
  }).join(icon('twisty')) + '</div>';
}));

// --- components/FieldsTable.js
// The fields of a model element, `field | type | note`, its identity first, the key of the table
customElements.define('win-fields-table', component(function (element) {
  var cells = rows(attribute(element, 'fields'));
  element.innerHTML = section('Fields', String(cells.length), '<table><tr><th>Field</th><th>Type</th><th>Note</th></tr>' + cells.map(function (row, index) {
    return '<tr><td class="field">' + (index === 0 && element.hasAttribute('identity') ? icon('key') : '') + escape(row[0]) + '</td><td>' + rich(row[1] || '') + '</td><td class="note">' + rich(row[2] || '') + '</td></tr>';
  }).join('') + '</table>');
}));

// --- components/FileView.js
// A file of a project on its page, read-only: `size`, `warning`, the text of a warning over it, such as that the file is too large and
// only its first megabyte shows, or that it is not text, and `text`, its lines, each `\n`, numbered from `first`, 1 unless given, in a gutter, in mono, as written
customElements.define('win-file-view', component(function (element) {
  var warning = attribute(element, 'warning');
  var lines = attribute(element, 'text').split('\\n');
  var first = Number(attribute(element, 'first', '1')) || 1;
  element.innerHTML = (warning ? '<p class="warning">' + icon('warning') + '<span>' + escape(warning) + '</span></p>' : '') +
    '<div class="lines"><pre class="gutter">' + lines.map(function (line, index) { return String(index + first); }).join('\n') + '</pre><pre class="text">' +
    escape(lines.join('\n')) + '</pre></div>';
}));

// --- components/FindBar.js
// Find in the page, at the top right of the editor, over the page: its box, with the text of `text`, what it found, `3 of 12` or `No
// results`, the one before and the next, and its close; every match on the page marked, case aside and literal, by the CSS Custom
// Highlight API, the current one stronger, `current` of them, the first by default. As one types, it finds again; Enter or the next
// goes to the next, Shift+Enter or the one before to the one before, and Escape or its close closes it and its marks
customElements.define('win-find-bar', component(function (element) {
  element.innerHTML = '<input type="text" spellcheck="false" autocomplete="off" placeholder="Find" aria-label="Find in the page">' +
    '<span class="n"></span><span class="btn prev" role="button" title="Previous match (Shift+Enter)">' + icon('up') + '</span>' +
    '<span class="btn next" role="button" title="Next match (Enter)">' + icon('down') + '</span>' +
    '<span class="btn close" role="button" title="Close (Escape)">' + icon('close') + '</span>';
  var input = element.querySelector('input');
  var count = element.querySelector('.n');
  var ranges = [], current = 0;
  var supported = typeof Highlight !== 'undefined' && window.CSS && CSS.highlights;
  input.value = attribute(element, 'text');
  function find() {
    var frame = element.closest('win-frame');
    var page = frame && frame.querySelector('.page');
    var needle = input.value.toLowerCase();
    ranges = [];
    if (page && needle) {
      var walker = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
      var nodes = [], starts = [], whole = '';
      for (var node = walker.nextNode(); node; node = walker.nextNode()) {
        if (node.parentElement && node.parentElement.closest('svg, input')) continue;
        nodes.push(node);
        starts.push(whole.length);
        whole += node.data;
      }
      var lower = whole.toLowerCase();
      var locate = function (offset) {
        var at = 0;
        while (at + 1 < starts.length && starts[at + 1] <= offset) at++;
        return at;
      };
      for (var at = lower.indexOf(needle); at >= 0 && ranges.length < 2000; at = lower.indexOf(needle, at + needle.length)) {
        var a = locate(at), b = locate(at + needle.length - 1);
        var range = document.createRange();
        range.setStart(nodes[a], at - starts[a]);
        range.setEnd(nodes[b], at + needle.length - starts[b]);
        ranges.push(range);
      }
    }
    current = Math.min(current, Math.max(0, ranges.length - 1));
    paint();
  }
  function paint() {
    if (supported) {
      CSS.highlights.set('win-find', new Highlight(...ranges));
      if (ranges.length) CSS.highlights.set('win-find-current', new Highlight(ranges[current]));
      else CSS.highlights.delete('win-find-current');
    }
    count.textContent = !input.value ? '' : ranges.length ? (current + 1) + ' of ' + ranges.length : 'No results';
    element.classList.toggle('none', !!input.value && !ranges.length);
  }
  function step(by) {
    if (!ranges.length) return;
    current = (current + by + ranges.length) % ranges.length;
    paint();
    var target = ranges[current].startContainer.parentElement;
    if (target) target.scrollIntoView({ block: 'center' });
  }
  function close() {
    element.hidden = true;
    if (supported) { CSS.highlights.delete('win-find'); CSS.highlights.delete('win-find-current'); }
  }
  input.addEventListener('input', function () { current = 0; find(); });
  input.addEventListener('keydown', function (event) {
    if (event.key === 'Enter') { event.preventDefault(); step(event.shiftKey ? -1 : 1); }
    if (event.key === 'Escape') close();
  });
  element.querySelector('.prev').addEventListener('click', function () { step(-1); });
  element.querySelector('.next').addEventListener('click', function () { step(1); });
  element.querySelector('.close').addEventListener('click', close);
  // Once the page of the frame is drawn
  whenParsed(function () {
    setTimeout(function () {
      current = Math.max(0, (Number(attribute(element, 'current')) || 1) - 1);
      find();
    }, 50);
  });
}));

// --- components/Frame.js
var SIDE = ['win-worksets', 'win-spec-search', 'win-spec-tree'];
var OVER = ['win-manage-menu', 'win-context-menu', 'win-notification', 'win-page-window', 'win-er-diagram', 'win-zoom-bubble'];

// The window: its header, the activity bar, the side bar, the editor, and the panel; what is inside it goes where its tag belongs
customElements.define('win-frame', component(function (element) {
  whenParsed(function () {
    var children = Array.prototype.slice.call(element.children);
    var panel = attribute(element, 'panel');
    function button(name, count) {
      return '<span class="hbtn' + (panel === name ? ' on' : '') + '">' + escape(name) + (count ? ' <span class="count">' + escape(count) + '</span>' : '') + '</span>';
    }
    element.innerHTML =
      '<div class="header"><span class="nav">' + icon('back') + '</span><span class="nav">' + icon('forward') + '</span><b>' + escape(attribute(element, 'hub')) + '</b>' +
      button('Open questions', attribute(element, 'questions')) + button('Format errors', attribute(element, 'problems', '0')) +
      button('Code issues', attribute(element, 'issues', '0')) + button('Output', '') +
      '<span class="stats">' + escape(attribute(element, 'stats')) + '</span></div>' +
      '<div class="body"><nav class="activity"><span class="view">' + icon('spec-hub') + '</span><span class="manage">' + icon('gear') + '</span></nav>' +
      '<aside class="side"></aside><div class="sash"></div><main class="editor"><div class="page"></div></main></div>';
    var side = element.querySelector('.side');
    var editor = element.querySelector('.editor');
    var page = element.querySelector('.page');
    children.forEach(function (child) {
      var tag = child.tagName.toLowerCase();
      if (SIDE.indexOf(tag) >= 0) {
        side.appendChild(child);
      } else if (tag === 'win-editor-tabs') {
        editor.insertBefore(child, page);
      } else if (tag === 'win-find-bar') {
        // Over the page, where it starts, as its top is left to it
        editor.insertBefore(child, page);
      } else if (tag === 'win-panel') {
        editor.appendChild(child);
      } else if (OVER.indexOf(tag) >= 0) {
        element.appendChild(child);
      } else {
        page.appendChild(child);
      }
    });
  });
}));

// --- components/GlossaryTerms.js
// The glossary on a page, a table per section: its search, live, which starts with the text of `search`, and its terms,
// `section | name | entry`, by section, Product or a context, each section under its heading, collapsed when `collapsed` names it, and its
// table, Term and Definition, a term a row; in an entry, `{Refund}` is a link, and `// TODO(Maxim):` at its start the mark of an open
// question of before 0.35; `questions`, the open questions and the decisions of the terms, `name | question | …` or `name | decision | …`,
// as an item body has them, a box each under the entry of its term, that of the term `focus` names marked as picked in the panel. The
// name on a heading is a link to the page of its context, or to the Product page, which a drawing opens not; a click elsewhere on the
// heading, or Enter or Space on its twisty, collapses or expands its section, and one icon does it to every section, Collapse all while a
// section shown is open, and Expand all while every one is collapsed. As one types, the search narrows the rows to those whose name or
// entry holds the text, in any case, marks it in them, and counts them, the sections that hold one open and the others hidden; Esc or its
// × clears it, and the sections collapsed before it are collapsed again
customElements.define('win-glossary', component(function (element) {
  var terms = rows(attribute(element, 'terms')).map(function (cells) {
    return { section: cells[0] || '', name: cells[1] || '', entry: cells[2] || '' };
  });
  var questions = rows(attribute(element, 'questions'));
  var focus = attribute(element, 'focus');
  // The boxes of the open questions and the decisions of a term
  function boxes(name) {
    return questions.filter(function (cells) { return cells[0] === name; }).map(function (cells) {
      return cells[1] === 'decision' ? openDecision(cells.slice(2)) : openQuestion(cells.slice(2), name === focus);
    }).join('');
  }
  element.innerHTML = '<div class="search"><span class="box">' + icon('filter') +
    '<input type="text" spellcheck="false" placeholder="Find a term by its name or a word of its definition" aria-label="Find a term">' +
    '<span class="clear" role="button" aria-label="Clear the search">' + icon('close') + '</span></span><span class="count"></span>' +
    '<span class="all" role="button" tabindex="0"></span>' +
    '</div><div class="terms"></div>';
  var input = element.querySelector('input');
  var box = element.querySelector('.box');
  var count = element.querySelector('.search > .count');
  var toggler = element.querySelector('.search > .all');
  var body = element.querySelector('.terms');
  // The sections collapsed: those of the analyst, and, while a search holds a text, those collapsed since it last changed
  var collapsed = {};
  var searching = {};
  list(attribute(element, 'collapsed')).forEach(function (name) {
    collapsed[name] = true;
  });

  function state() {
    return input.value.trim() ? searching : collapsed;
  }

  // The text, escaped, each place that holds the query, in any case, marked
  function marked(text, query) {
    if (!query) {
      return escape(text);
    }
    var lower = text.toLowerCase(), needle = query.toLowerCase(), html = '', from = 0, at;
    while ((at = lower.indexOf(needle, from)) >= 0) {
      html += escape(text.slice(from, at)) + '<mark>' + escape(text.slice(at, at + needle.length)) + '</mark>';
      from = at + needle.length;
    }
    return html + escape(text.slice(from));
  }

  // An entry: its `// TODO` mark, if any, then its text, its links in the accent
  function entry(text, query) {
    var todo = /^(\/\/ TODO(?:\([^)]*\))?:?)\s*(.*)$/.exec(text);
    var rest = todo ? todo[2] : text;
    return (todo ? '<span class="todo">' + marked(todo[1], query) + '</span> ' : '') + rest.split(/\{([^}]+)\}/).map(function (part, index) {
      return index % 2 ? '<span class="ref">' + marked(part, query) + '</span>' : marked(part, query);
    }).join('');
  }

  function draw() {
    var query = input.value.trim();
    var needle = query.toLowerCase();
    var shown = terms.filter(function (term) {
      return !query || (term.name + '\n' + term.entry.replace(/[{}]/g, '')).toLowerCase().indexOf(needle) >= 0;
    });
    var sections = [];
    shown.forEach(function (term) {
      if (sections.indexOf(term.section) < 0) {
        sections.push(term.section);
      }
    });
    var closed = state();
    box.classList.toggle('on', input.value !== '');
    count.textContent = query ? shown.length + ' of ' + terms.length : String(terms.length);
    // Collapse all while a section shown is open, Expand all while every one is collapsed
    var expand = sections.length > 0 && sections.every(function (name) { return closed[name]; });
    var text = expand ? 'Expand all sections' : 'Collapse all sections';
    toggler.innerHTML = icon(expand ? 'expand-all' : 'collapse-all');
    toggler.setAttribute('data-act', expand ? 'expand' : 'collapse');
    toggler.setAttribute('title', text);
    toggler.setAttribute('aria-label', text);
    body.innerHTML = shown.length ? sections.map(function (name) {
      var under = shown.filter(function (term) { return term.section === name; });
      var open = !closed[name];
      var product = name === 'Product';
      return '<section class="sec' + (open ? '' : ' collapsed') + '"><h2 class="head" data-section="' + escape(name) + '">' +
        '<span class="tw" role="button" tabindex="0" aria-expanded="' + open + '" aria-label="' + (open ? 'Collapse ' : 'Expand ') + escape(name) + '">' +
        icon(open ? 'twisty-open' : 'twisty') + '</span><win-kind-tile kind="' + (product ? 'PRD' : 'CTX') + '"></win-kind-tile>' +
        '<a class="name" role="link" tabindex="0" title="' + (product ? 'Open the Product page' : 'Open the context ' + escape(name)) + '">' + escape(name) + '</a>' +
        '<span class="count">' + under.length + '</span></h2>' +
        (open ? '<table><colgroup><col class="name-col"><col></colgroup><thead><tr><th>Term</th><th>Definition</th></tr></thead><tbody>' +
          under.map(function (term) {
            return '<tr><td class="term">' + marked(term.name, query) + '</td><td class="def">' + entry(term.entry, query) + boxes(term.name) + '</td></tr>';
          }).join('') + '</tbody></table>' : '') + '</section>';
    }).join('') : '<p class="none">None.</p>';
  }

  // Collapse or expand a section, its twisty focused again when the keyboard did it
  function toggle(name, focus) {
    var closed = state();
    closed[name] = !closed[name];
    draw();
    if (focus) {
      Array.prototype.forEach.call(body.querySelectorAll('.head'), function (head) {
        if (head.getAttribute('data-section') === name) {
          head.querySelector('.tw').focus();
        }
      });
    }
  }

  // Collapse every section shown, or expand them all
  function all(act) {
    var closed = state();
    Object.keys(closed).forEach(function (name) {
      delete closed[name];
    });
    if (act === 'collapse') {
      Array.prototype.forEach.call(body.querySelectorAll('.head'), function (head) {
        closed[head.getAttribute('data-section')] = true;
      });
    }
    draw();
  }

  function clear() {
    input.value = '';
    searching = {};
    draw();
  }

  input.value = attribute(element, 'search');
  input.addEventListener('input', function () {
    searching = {};
    draw();
  });
  input.addEventListener('keydown', function (event) {
    if (event.key === 'Escape') {
      clear();
    }
  });
  element.querySelector('.clear').addEventListener('click', function () {
    clear();
    input.focus();
  });
  toggler.addEventListener('click', function () {
    all(toggler.getAttribute('data-act'));
  });
  toggler.addEventListener('keydown', function (event) {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      all(toggler.getAttribute('data-act'));
    }
  });
  // A click on a heading collapses or expands its section, but on its name, a link
  body.addEventListener('click', function (event) {
    var head = event.target.closest('.head');
    if (head && !event.target.closest('.name')) {
      toggle(head.getAttribute('data-section'), false);
    }
  });
  body.addEventListener('keydown', function (event) {
    var twisty = event.target.closest('.tw');
    if (twisty && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      toggle(twisty.closest('.head').getAttribute('data-section'), true);
    }
  });
  draw();
}));

// --- components/ItemBody.js
// The body of an item, after its fields, under no heading: its blocks, each `kind | …`, a paragraph `p | text`, a list `ul | entry | entry` or
// `ol | entry | entry`, a table `table | head / head | cell / cell`, its first row its header, a fenced block of code `code | info | line | line`,
// a quote `quote | text`, an open question `question | qid | severity | kind | owner | question | quotes | problem | readings | proposed`,
// and a decision `decision | qid | decided-by | decided-on | question | decision`, each a box of its own; in a text, `{UC-4}` is a link, a
// word in backticks code, and `// TODO(Maxim):`, of a specification of before 0.35, the mark of an open question, and `Proposed:` after it the
// mark of its proposed answer; an inline link, `[text](target)`, is a term when its target is in the glossary, a
// page outside when it is a URL, with its icon, and else a link to a page of the specification, each with its target as its tooltip
customElements.define('win-item-body', component(function (element) {
  function link(match, label, target) {
    if (/^https?:/.test(target)) {
      return '<span class="link web" title="' + target + '">' + label + icon('popout') + '</span>';
    }
    return '<span class="' + (/glossary\.md#/.test(target) ? 'term' : 'link') + '" title="' + target + '">' + label + '</span>';
  }
  function text(value) {
    var at = value.indexOf('// TODO');
    var html = escape(at < 0 ? value : value.slice(0, at)).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\[([^\]]*)\]\(([^)\s]+)\)/g, link)
      .replace(/\{([^}]+)\}/g, '<span class="ref">$1</span>');
    if (at < 0) {
      return html;
    }
    var mark = /^(\/\/ TODO(?:\([^)]*\))?:?)\s*([\s\S]*?)(?:\s*(Proposed:)\s*([\s\S]*))?$/.exec(value.slice(at));
    return html + '<span class="todo">' + escape(mark[1]) + '</span> ' + text(mark[2]) + (mark[3] ? ' <span class="todo">' + mark[3] + '</span> ' + text(mark[4]) : '');
  }
  element.innerHTML = rows(attribute(element, 'blocks')).map(function (cells) {
    var kind = cells[0], rest = cells.slice(1);
    if (kind === 'ul' || kind === 'ol') {
      return '<' + kind + '>' + rest.map(function (entry) { return '<li>' + text(entry) + '</li>'; }).join('') + '</' + kind + '>';
    }
    if (kind === 'table') {
      var lines = rest.map(function (row) { return row.split('/').map(function (cell) { return cell.trim(); }); });
      return '<table>' + lines.map(function (row, index) {
        var tag = index === 0 ? 'th' : 'td';
        return '<tr>' + row.map(function (cell) { return '<' + tag + '>' + text(cell) + '</' + tag + '>'; }).join('') + '</tr>';
      }).join('') + '</table>';
    }
    if (kind === 'code') {
      return '<pre>' + escape(rest.slice(1).join('\n')) + '</pre>';
    }
    if (kind === 'question') {
      return openQuestion(rest);
    }
    if (kind === 'decision') {
      return openDecision(rest);
    }
    if (kind === 'quote') {
      return '<blockquote>' + text(rest.join(' | ')) + '</blockquote>';
    }
    return '<p>' + text(rest.join(' | ')) + '</p>';
  }).join('');
}));

// --- components/ItemHeader.js
// The head of a page: the kind line, the ID and the name, its status, how far it is implemented, `progress`, with its count,
// `progress-count`, the sources that it contradicts, `contradicts`, and its star, its description, and its fields, `label | value`
customElements.define('win-item-header', component(function (element) {
  var place = rows(attribute(element, 'place'))[0];
  var kind = attribute(element, 'kind');
  var version = attribute(element, 'version');
  var status = attribute(element, 'status');
  element.innerHTML = '<div class="kindline">' + (kind === 'folder' || kind === 'dir' ? icon('folder') : kind === 'file' || kind === 'repository' ? icon(kind) : '<win-kind-tile kind="' + escape(kind) + '"></win-kind-tile>') +
    '<span>' + escape(attribute(element, 'kind-name')) + '</span>' +
    (place ? '<span class="chip"><win-kind-tile kind="' + escape(place[0]) + '"></win-kind-tile><span>' + escape(place[1]) + '</span></span>' : '') +
    (attribute(element, 'product') ? '<span>· ' + escape(attribute(element, 'product')) + '</span>' : '') +
    (version ? '<span>· SpecsHub ' + escape(version) + '</span>' : '') +
    '<span class="file">' + escape(attribute(element, 'file')) + '</span></div>' +
    '<h1><span class="id">' + escape(attribute(element, 'item')) + '</span><span class="name">' + escape(attribute(element, 'name')) + '</span>' +
    (status ? '<win-status-badge status="' + escape(status) + '"></win-status-badge>' : '') +
    (element.hasAttribute('progress') ? '<span class="progress"><win-progress-sign state="' + escape(attribute(element, 'progress')) + '"></win-progress-sign>' +
      escape(attribute(element, 'progress-count')) + '</span>' : '') +
    (element.hasAttribute('contradicts') ? '<win-contradicts-sign of="' + escape(attribute(element, 'contradicts')) + '"></win-contradicts-sign>' : '') +
    '<span class="acts">' + (element.hasAttribute('action') ? '<span class="btn">' + icon('popout') + escape(attribute(element, 'action')) + '</span>' : '') +
    (kind === 'dir' || kind === 'file' ? '' : '<span class="star' + (element.hasAttribute('starred') ? ' on' : '') + '">' + icon(element.hasAttribute('starred') ? 'star-on' : 'star') + '</span>') + '</span></h1>' +
    (attribute(element, 'description') ? '<p class="desc">' + rich(attribute(element, 'description')) + '</p>' : '') +
    '<dl>' + rows(attribute(element, 'fields')).map(function (cells) {
      return '<dt>' + escape(cells[0]) + '</dt><dd>' + rich(cells[1] || '') + '</dd>';
    }).join('') + '</dl>';
}));

// --- components/ItemTable.js
// A section of a page that lists items or groups: its title, its count, its head, and its rows; None when it has none
customElements.define('win-item-table', component(function (element) {
  var cells = rows(attribute(element, 'rows'));
  var head = list(attribute(element, 'head').split('|').join(';'));
  element.innerHTML = section(attribute(element, 'heading'), element.hasAttribute('count') ? attribute(element, 'count') : String(cells.length),
    cells.length ? table(head, cells) : '<p class="none">None.</p>');
}));

// --- components/KindTile.js
// A kind tile: the letters of the kind of an item, in the colours of its realm
customElements.define('win-kind-tile', component(function (element) {
  element.textContent = attribute(element, 'kind');
}));

// --- components/ManageMenu.js
// The Manage menu of the gear, with its submenu Themes open when `open` names it
customElements.define('win-manage-menu', component(function (element) {
  function choices(title, names, on) {
    return '<div class="group">' + escape(title) + '</div>' + names.map(function (name) {
      return '<div class="item">' + (name === on ? icon('check') : '<span class="gap"></span>') + escape(name) + '</div>';
    }).join('');
  }
  var open = attribute(element, 'open') === 'Themes';
  element.innerHTML = '<div class="menu"><div class="item">Output</div><div class="item">Open Log Folder</div><div class="sep"></div><div class="item' + (open ? ' on' : '') +
    '">Themes' + icon('twisty') + '</div><div class="sep"></div><div class="item">Check for Updates</div></div>' +
    (open ? '<div class="menu sub">' + choices('Look', ['Warm', 'Code editor'], attribute(element, 'look', 'Warm')) +
      choices('Appearance', ['System', 'Light', 'Dark'], attribute(element, 'appearance', 'System')) +
      choices('Folder icons', ['Muted', 'By realm'], attribute(element, 'icons', 'Muted')) + '</div>' : '');
}));

// --- components/Notification.js
// A notification at the bottom right: its icon, of its tone, its message, the step under way with a moving bar, the last lines of what
// failed, the command it gives to copy, its buttons, the last one the primary, and its close button
customElements.define('win-notification', component(function (element) {
  var tone = attribute(element, 'tone', 'info');
  var command = attribute(element, 'command');
  var output = list(attribute(element, 'output'));
  var actions = list(attribute(element, 'actions'));
  element.className = tone;
  element.innerHTML = icon({ warning: 'warning', success: 'check' }[tone] || 'info') + '<div class="message"><p>' + escape(attribute(element, 'message')) + '</p>' +
    (element.hasAttribute('busy') ? '<div class="busy"></div>' : '') +
    (output.length ? '<div class="output">' + output.map(escape).join('<br>') + '</div>' : '') +
    (command ? '<p class="command"><code>' + escape(command) + '</code><span class="btn">Copy</span></p>' : '') +
    (actions.length ? '<p class="actions">' + actions.map(function (name, at) {
      return '<span class="btn' + (at === actions.length - 1 ? '' : ' secondary') + '">' + escape(name) + '</span>';
    }).join('') + '</p>' : '') + '</div>' + icon('close');
}));

// --- components/OpenQuestion.js
// An open question as a box: `qid`, e.g. `Q-4`, `severity`, high, medium, or low, `kind`, `owner`, `question`, `quotes`, a list, each
// `where: "words"`, `problem`, `readings`, a list, `…` last when more are possible, and `proposed`; with `decided`, a decision: `decided-by`,
// `decided-on`, `decision`, and `sources`, a list, `agent` as `decided-by` for one that an agent took from them; `focus` marks the one picked in the panel. In a text, `{Maxim}` is a link and a word in backticks code
customElements.define('win-open-question', component(function (element) {
  function text(value) {
    return escape(value).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\{([^}]+)\}/g, '<span class="ref">$1</span>');
  }
  var decided = element.hasAttribute('decided');
  var head = icon(decided ? 'info' : attribute(element, 'severity') === 'high' ? 'caution' : 'warning') + '<span class="qid">' + escape(attribute(element, 'qid')) + '</span>';
  if (decided) {
    head += '<span class="word">Decided</span>' + (attribute(element, 'decided-by') === 'agent' ? '<span class="agent">by agent</span>' : '<span>by ' + text(attribute(element, 'decided-by')) + '</span>') + '<span class="on">on ' + escape(attribute(element, 'decided-on')) + '</span>';
  } else {
    head += '<span class="word">' + escape(attribute(element, 'severity')) + '</span>' +
      (attribute(element, 'kind') ? '<span class="kind">' + escape(attribute(element, 'kind')) + '</span>' : '') +
      (attribute(element, 'owner') ? '<span>' + text(attribute(element, 'owner')) + '</span>' : '');
  }
  var html = '<div class="head">' + head + '</div><p class="question">' + text(attribute(element, 'question')) + '</p>';
  if (decided) {
    html += '<p class="decision">' + text(attribute(element, 'decision')) + '</p>';
    var sources = list(attribute(element, 'sources'));
    if (sources.length) {
      html += '<p class="sources"><span class="label">Derived from</span></p><ul>' + sources.map(function (source) {
        return '<li>' + text(source) + '</li>';
      }).join('') + '</ul>';
    }
  } else {
    html += list(attribute(element, 'quotes')).map(function (quote) {
      var at = quote.indexOf('"');
      var where = at > 0 ? quote.slice(0, at).replace(/[,:]\s*$/, '') : '';
      return '<blockquote>' + (where ? '<span class="where">' + text(where) + '</span>' : '') + text(at >= 0 ? quote.slice(at) : quote) + '</blockquote>';
    }).join('');
    var readings = list(attribute(element, 'readings'));
    if (attribute(element, 'problem')) {
      html += '<p class="problem">' + text(attribute(element, 'problem')) + '</p>';
    }
    if (readings.length) {
      html += '<ul class="readings">' + readings.map(function (reading) {
        return '<li' + (reading === '…' ? ' class="more"' : '') + '>' + text(reading) + '</li>';
      }).join('') + '</ul>';
    }
    if (attribute(element, 'proposed')) {
      html += '<p class="proposed"><span class="label">Proposed</span> ' + text(attribute(element, 'proposed')) + '</p>';
    }
  }
  element.innerHTML = html;
}));

// --- components/PageSection.js
// A section of a page, around what is in it: its head, a twisty, its heading in capitals, its count, and its action; the heading that
// what is in it draws is hidden. A click on the head, or Enter or Space on its twisty, folds it or unfolds it; `emphasis` marks the
// section that the page is about, under a thick rule, its heading larger; and the action of Paths, the icon Collapse extensions, its
// name in `action`, folds every extension in it, and is Expand extensions while they are all folded, which unfolds them
customElements.define('win-page-section', component(function (element) {
  var heading = attribute(element, 'heading');
  var action = attribute(element, 'action');
  var head = document.createElement('div');
  head.className = 'head';
  head.innerHTML = '<span class="tw" role="button" tabindex="0" aria-expanded="' + !element.hasAttribute('collapsed') + '" aria-label="Fold ' + escape(heading) + '">' +
    icon('twisty-open') + '</span><h2>' + escape(heading) + '</h2>' +
    (attribute(element, 'count') ? '<span class="count">' + escape(attribute(element, 'count')) + '</span>' : '') +
    (action ? '<span class="act" role="button" tabindex="0" title="' + escape(action) + '" aria-label="' + escape(action) + '">' + icon('collapse-all') + '</span>' : '');
  element.insertBefore(head, element.firstChild);
  function extensions() {
    return Array.prototype.slice.call(element.querySelectorAll('win-uc-path:not([main])'));
  }
  function folded() {
    var all = extensions();
    return all.length > 0 && all.every(function (path) { return path.hasAttribute('collapsed'); });
  }
  function act() {
    var all = !folded();
    extensions().forEach(function (path) { fold(path, all); });
  }
  element.addEventListener('click', function (event) {
    if (event.target.closest('.act') && event.target.closest('win-page-section') === element) {
      act();
    } else if (event.target.closest('.head') === head) {
      fold(element, !element.hasAttribute('collapsed'));
    }
    var button = head.querySelector('.act');
    if (button) {
      var expand = folded();
      var text = expand ? action.replace(/^Collapse/, 'Expand') : action;
      button.innerHTML = icon(expand ? 'expand-all' : 'collapse-all');
      button.setAttribute('title', text);
      button.setAttribute('aria-label', text);
    }
  });
  head.addEventListener('keydown', function (event) {
    if ((event.key === 'Enter' || event.key === ' ') && event.target.closest('.tw, .act')) {
      event.preventDefault();
      event.target.click();
    }
  });
}));

// --- components/PageSections.js
// The bar of the sections of a page, `name | count`, the one that `emphasis` names in bold; it stays over the page as the page scrolls, a
// click on a section goes to it, unfolded, and marks it, and the section in view is marked, the last whose top is under the bar; at its
// end, the icon Collapse all folds every section of the page to its head, and Expand all, while every one is folded, unfolds them all,
// what is inside them, such as the extensions of Paths, as it was
customElements.define('win-page-sections', component(function (element) {
  var emphasis = attribute(element, 'emphasis');
  var picked = null;
  element.innerHTML = rows(attribute(element, 'sections')).map(function (cells, index) {
    return '<a data-section="' + escape(cells[0]) + '"' + (cells[0] === emphasis ? ' class="emphasis"' : '') + (index === 0 ? ' aria-current="location"' : '') +
      ' title="Go to ' + escape(cells[0]) + '">' + escape(cells[0]) + (cells[1] ? ' <span class="count">' + escape(cells[1]) + '</span>' : '') + '</a>';
  }).join('') + '<span class="all" role="button" tabindex="0" title="Collapse all sections" aria-label="Collapse all sections">' + icon('collapse-all') + '</span>';
  var toggle = element.querySelector('.all');
  // The sections of the page, a group of the section Components among them, but not one drawn in a thumbnail of a card
  function sections() {
    return Array.prototype.slice.call(scroller(element).querySelectorAll('win-page-section')).filter(function (section) { return !section.closest('.stage'); });
  }
  function folded() {
    var all = sections();
    return all.length > 0 && all.every(function (section) { return section.hasAttribute('collapsed'); });
  }
  // The toggle shows what it does next, after any click on the page, as a click on the head of a section or on a pill changes it
  function label() {
    var expand = folded();
    var text = expand ? 'Expand all sections' : 'Collapse all sections';
    toggle.innerHTML = icon(expand ? 'expand-all' : 'collapse-all');
    toggle.setAttribute('title', text);
    toggle.setAttribute('aria-label', text);
  }
  toggle.addEventListener('click', function () {
    var shut = !folded();
    sections().forEach(function (section) { fold(section, shut); });
  });
  toggle.addEventListener('keydown', function (event) {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      toggle.click();
    }
  });
  document.addEventListener('click', label);
  function mark() {
    var page = scroller(element);
    var shown = picked;
    if (!shown) {
      var limit = under(page) + 24;
      sections().forEach(function (section) {
        if (within(page, section) <= limit) {
          shown = section;
        }
      });
    }
    element.querySelectorAll('a').forEach(function (link, index) {
      var on = shown ? link.getAttribute('data-section') === shown.getAttribute('heading') : index === 0;
      if (on) {
        link.setAttribute('aria-current', 'location');
      } else {
        link.removeAttribute('aria-current');
      }
    });
  }
  element.addEventListener('click', function (event) {
    var link = event.target.closest('a[data-section]');
    var target = null;
    sections().forEach(function (section) {
      if (link && section.getAttribute('heading') === link.getAttribute('data-section')) {
        target = section;
      }
    });
    if (target) {
      fold(target, false);
      picked = target;
      go(element, target);
      mark();
    }
  });
  // The section picked stays marked while the page scrolls to it, until the analyst scrolls or clicks
  ['wheel', 'keydown', 'mousedown', 'touchstart'].forEach(function (name) {
    document.addEventListener(name, function () {
      picked = null;
    }, true);
  });
  document.addEventListener('scroll', function (event) {
    if (event.target === scroller(element) || (event.target === document && scroller(element) === document.scrollingElement)) {
      mark();
    }
  }, true);
}));

// --- components/PageWindow.js
// A page of a product that the checker writes, in a window of its own beside the main one: its title, and the page, here a stand-in
// of an anatomy, its switches, its drawing, and the tip of a part pinned
customElements.define('win-page-window', component(function (element) {
  element.innerHTML = '<div class="title"><span>' + escape(attribute(element, 'caption')) + '</span>' + icon('minimize') + icon('maximize') + icon('close') + '</div>' +
    '<div class="page"><p class="crumb">' + escape(attribute(element, 'channel')) + ' · interaction context</p><p class="switches">' +
    list(attribute(element, 'switches')).map(function (name, index) { return '<span' + (index === 0 ? ' class="on"' : '') + '>' + escape(name) + '</span>'; }).join('') +
    '</p><h3>' + escape(attribute(element, 'heading')) + '</h3><div class="screen"><i></i><i></i><i class="pinned"></i><i></i></div>' +
    '<div class="tip"><b>' + escape(attribute(element, 'part')) + '</b><span>' + escape(attribute(element, 'tip')) + '</span></div></div>';
}));

// --- components/PanelTabs.js
// The panel under the editor: its tabs, the bar of the one open, and its lines; the open questions, `where | ID | item | severity | kind |
// who | question`, the severity in the colour of its alert, high first, the format errors, `place | rule | message`, the code issues,
// `where | ID | severity | what is wrong | owner | consequence | fix`, high first, or the log, `time | level | message`
customElements.define('win-panel', component(function (element) {
  var tab = attribute(element, 'tab', 'Open questions');
  var cells = rows(attribute(element, 'lines'));
  var bar = tab === 'Output'
    ? segment(['This run', 'Last hour', 'Today', '7 days'], 'This run') + '<span class="label">Levels</span>' + segment(['All', 'Warnings', 'Errors'], 'All') + '<span class="btn">Copy</span>'
    : tab === 'Open questions'
      ? '<span class="label">Who</span>' + segment(['All', 'Maxim'], attribute(element, 'who', 'All')) +
        '<span class="label">high first</span><span class="box">' + icon('filter') + '<span class="hint">Filter</span></span>'
      : tab === 'Code issues'
        ? '<span class="box">' + icon('filter') + '<span class="hint">Filter</span></span>'
        : '';
  element.innerHTML = '<div class="head">' + ['Open questions', 'Format errors', 'Code issues', 'Output'].map(function (name) {
    return '<span class="tab' + (name === tab ? ' on' : '') + '">' + escape(name) + (name !== 'Output' && name === tab ? ' <span class="count">' + cells.length + '</span>' : '') + '</span>';
  }).join('') + '<span class="bar">' + bar + '</span>' + icon('close') + '</div><div class="lines">' + cells.map(function (row) {
    var level = tab === 'Output' ? ' ' + escape(String(row[1]).toLowerCase()) : '';
    return '<div class="line' + level + '">' + row.map(function (cell, index) {
      var severity = (tab === 'Open questions' || tab === 'Code issues') && /^(high|medium|low)$/.test(cell) ? ' severity ' + cell : '';
      return '<span class="c' + index + severity + '">' + rich(cell) + '</span>';
    }).join('') + '</div>';
  }).join('') + '</div>';
}));

// --- components/PartsTable.js
// The parts of an interaction context, `component | does | steps | shows`
customElements.define('win-parts-table', component(function (element) {
  var cells = rows(attribute(element, 'parts'));
  element.innerHTML = section('Parts', String(cells.length), '<table><tr><th>Component</th><th>Does</th><th>Steps</th><th>Shows</th></tr>' + cells.map(function (row) {
    return '<tr><td>' + rich('[CMP] ' + row[0]) + '</td><td class="does">' + escape(row[1]) + '</td><td class="steps">' + rich(row[2] || '') + '</td><td>' + rich(row[3] || '') + '</td></tr>';
  }).join('') + '</table>');
}));

// --- components/ProgressList.js
// The goals, the use cases of a goal, or the Scenarios of a use case, each with how far it is implemented: `summary`, what the use cases come
// to, `total | verified | not verified yet | partly | not implemented | with no Scenarios`, none for a list of Scenarios; `rows`, `depth | kind
// | state | chip | name | note | count | parts | contradicts`, the kind goal, use-case, or check, with `aside` for one that is not counted; the parts of a
// goal the states of its use cases, a segment of its bar each, and of a check the paths and the requirements that it checks; and `open`, the
// rows open at first, by their IDs, or their names; `contradicts` the sources that a use case states it departs from, if any. A click on a row with rows under it, or Enter or Space on its twisty, opens it, or folds it
customElements.define('win-progress-list', component(function (element) {
  var open = list(attribute(element, 'open'));
  var lines = rows(attribute(element, 'rows')).map(function (cells) {
    return { depth: Number(cells[0]) || 0, kind: cells[1] || '', state: cells[2] || 'none', chip: cells[3] || '', name: cells[4] || '', note: cells[5] || '', count: cells[6] || '',
      parts: list((cells[7] || '').split(',').join(';')), contradicts: cells[8] || '' };
  });
  function sign(state) {
    return '<win-progress-sign state="' + escape(state) + '"></win-progress-sign>';
  }
  function summary(numbers) {
    var done = Number(numbers[1]) + Number(numbers[2]);
    return '<div class="sum"><b>' + done + ' of ' + escape(numbers[0]) + (numbers[0] === '1' ? ' use case' : ' use cases') + ' implemented</b>' +
      [['verified', 'verified'], ['implemented', 'not verified yet'], ['partly', 'partly'], ['open', 'not implemented'], ['none', 'with no Scenarios']].map(function (key, index) {
        return '<span class="key">' + sign(key[0]) + escape(numbers[index + 1]) + ' ' + key[1] + '</span>';
      }).join('') + '</div>';
  }
  function bar(states) {
    return '<span class="bar">' + states.map(function (state) { return '<i class="' + escape(state) + '"></i>'; }).join('') + '</span>';
  }
  var numbers = rows(attribute(element, 'summary'))[0];
  element.innerHTML = (numbers ? summary(numbers) : '') + lines.map(function (line, index) {
    var opens = index + 1 < lines.length && lines[index + 1].depth > line.depth;
    var key = line.chip.replace(/^\[\w+\]\s*/, '') || line.name;
    var shown = open.indexOf(key) >= 0;
    var goal = line.kind.indexOf('goal') === 0;
    return '<div class="row ' + escape(line.kind) + '" style="--depth: ' + line.depth + '" data-depth="' + line.depth + '"' + (opens ? ' data-open="' + shown + '"' : '') + '>' +
      (opens ? '<span class="tw" role="button" tabindex="0" aria-expanded="' + shown + '" aria-label="Fold ' + escape(key) + '">' + icon('twisty-open') + '</span>' : '<span class="tw"></span>') +
      '<span class="slot">' + sign(line.state) + '</span>' +
      (goal ? '' : line.parts.map(function (part) { return '<span class="label">' + escape(part) + '</span>'; }).join('')) + (line.chip ? rich(line.chip) : '') +
      (line.contradicts ? '<win-contradicts-sign of="' + escape(line.contradicts) + '"></win-contradicts-sign>' : '') +
      '<span class="name" title="' + escape(line.name) + '">' + escape(line.name) + '</span>' + (line.note || !goal ? '<span class="note">' + escape(line.note) + '</span>' : '') +
      (goal ? bar(line.parts) : '') + (line.kind.indexOf('check') === 0 ? '' : '<span class="tally' + (/^no /.test(line.count) ? ' none' : '') + '">' + escape(line.count) + '</span>') + '</div>';
  }).join('');
  // Each row shown unless one over it, of a lower depth, is folded
  function show() {
    var foldedAt = null;
    element.querySelectorAll('.row').forEach(function (row) {
      var depth = Number(row.getAttribute('data-depth'));
      row.hidden = foldedAt !== null && depth > foldedAt;
      if (!row.hidden) {
        foldedAt = row.getAttribute('data-open') === 'false' ? depth : null;
      }
    });
  }
  element.addEventListener('click', function (event) {
    var row = event.target.closest('.row[data-open]');
    if (row && !event.target.closest('.chip')) {
      var unfold = row.getAttribute('data-open') !== 'true';
      row.setAttribute('data-open', String(unfold));
      row.querySelector('.tw').setAttribute('aria-expanded', String(unfold));
      show();
    }
  });
  element.addEventListener('keydown', function (event) {
    if ((event.key === 'Enter' || event.key === ' ') && event.target.closest('.tw')) {
      event.preventDefault();
      event.target.click();
    }
  });
  show();
}));

// --- components/ProgressSign.js
// How far a goal, a use case, a Scenario, or a path is implemented, `state`, verified, implemented, partly, or open, its word, or `tip`, its
// tooltip; `none`, for what has no Scenarios, draws nothing
customElements.define('win-progress-sign', component(function (element) {
  var WORD = { verified: 'verified', implemented: 'implemented', partly: 'partly implemented', open: 'not implemented' };
  var ring = '<circle cx="8" cy="8" r="6.4"/>';
  var DRAW = {
    verified: '<circle class="fill" cx="8" cy="8" r="6.4"/><path class="on" d="M5.2 8.3l2 2 3.6-4.3"/>',
    implemented: ring + '<path d="M5.2 8.3l2 2 3.6-4.3"/>',
    partly: ring + '<path class="fill" d="M8 1.6a6.4 6.4 0 0 0 0 12.8Z"/>',
    open: ring
  };
  var state = attribute(element, 'state');
  if (!DRAW[state]) {
    return;
  }
  var tip = attribute(element, 'tip') || WORD[state];
  element.setAttribute('role', 'img');
  element.setAttribute('title', tip);
  element.setAttribute('aria-label', tip);
  element.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true">' + DRAW[state] + '</svg>';
}));

// --- components/RequirementCard.js
// A requirement of a use case, a rule of an element, or a grant of an access rule, as a card in the section of what holds it, which
// draws the heading: `item` and `kind`, its kind tile, `R` when none, `name`, `status`, `at`, where it applies, `text`, its statement,
// its fields, `label | value`, and its body, `blocks`, as <win-item-body> takes them
customElements.define('win-requirement-card', component(function (element) {
  var status = attribute(element, 'status');
  var blocks = attribute(element, 'blocks');
  element.innerHTML = '<div class="card"><div class="head">' + rich('[' + attribute(element, 'kind', 'R') + '] ' + attribute(element, 'item')) +
    '<span class="name">' + escape(attribute(element, 'name')) + '</span>' +
    (status ? '<win-status-badge status="' + escape(status) + '"></win-status-badge>' : '') +
    (attribute(element, 'at') ? '<span class="at">at ' + rich(attribute(element, 'at')) + '</span>' : '') + '</div>' +
    (attribute(element, 'text') ? '<p class="text">' + rich(attribute(element, 'text')) + '</p>' : '') +
    '<dl>' + rows(attribute(element, 'fields')).map(function (cells) {
      return '<dt>' + escape(cells[0]) + '</dt><dd>' + rich(cells[1] || '') + '</dd>';
    }).join('') + '</dl>' +
    (blocks ? '<win-item-body blocks="' + escape(blocks) + '"></win-item-body>' : '') + '</div>';
}));

// --- components/Scenario.js
// A Scenario on the page of its Feature: `item`, its ID, its `name`, its `status`, how far it is implemented, `progress`, what it
// `verifies`, and its `steps`, as the components of these two take them
customElements.define('win-scenario', component(function (element) {
  element.innerHTML = '<h3 class="title">' + rich('[SC] ' + attribute(element, 'item')) + '<span>' + escape(attribute(element, 'name')) + '</span>' +
    '<win-status-badge status="' + escape(attribute(element, 'status')) + '"></win-status-badge>' +
    (element.hasAttribute('progress') ? '<win-progress-sign state="' + escape(attribute(element, 'progress')) + '"></win-progress-sign>' : '') + '</h3>' +
    (element.hasAttribute('verifies') ? '<win-scenario-verifies verifies="' + escape(attribute(element, 'verifies')) + '"></win-scenario-verifies>' : '') +
    '<win-scenario-steps steps="' + escape(attribute(element, 'steps')) + '"></win-scenario-steps>';
}));

// --- components/ScenarioSteps.js
// The steps of a Scenario, `steps`, as its file writes them, the keyword in bold
customElements.define('win-scenario-steps', component(function (element) {
  element.innerHTML = '<ol>' + list(attribute(element, 'steps')).map(function (step) {
    return '<li>' + escape(step).replace(/^(Given|When|Then|And|But) /, '<b>$1</b> ') + '</li>';
  }).join('') + '</ol>';
}));

// --- components/ScenarioVerifies.js
// What a Scenario verifies, `verifies`, its tags but its ID, its status, and its flag: `kind | ID | name`, a chip each, its name its
// tooltip; with no kind, a tag that names no item
customElements.define('win-scenario-verifies', component(function (element) {
  element.innerHTML = '<div class="tags"><span>Verifies</span>' + rows(attribute(element, 'verifies')).map(function (cells) {
    return cells[0] ? '<span title="' + escape(cells[2]) + '">' + rich('[' + cells[0] + '] ' + cells[1]) + '</span>' :
      '<span class="unlinked" title="names no item of the product">' + escape(cells[1]) + '</span>';
  }).join('') + '</div>';
}));

// --- components/ScenariosHeading.js
// The heading of the Scenarios on the page of a Feature, with their `count`
customElements.define('win-scenarios-heading', component(function (element) {
  element.innerHTML = section('Scenarios', attribute(element, 'count'), '');
}));

// --- components/SpecSearch.js
// The search of the tree: by Names or by Contents, and its box, with the `count` of what it found at its end
customElements.define('win-spec-search', component(function (element) {
  var mode = attribute(element, 'mode', 'Names');
  var text = attribute(element, 'text');
  var count = attribute(element, 'count');
  // `busy`: a search runs, or the files are listed, a short bar moving along the bottom edge of the box
  var busy = element.hasAttribute('busy') ? '<span class="busy"><span></span></span>' : '';
  element.innerHTML = segment(['Names', 'Contents'], mode) + '<span class="box' + (text ? ' on' : '') + '">' + icon('filter') + busy +
    (text ? '<span>' + escape(text) + '</span>' : '<span class="hint">' + (mode === 'Names' ? 'Find items, rules, and files by name' : 'Search the text of the items and the files') + '</span>') +
    (text && count ? '<span class="found">' + escape(count) + '</span>' : '') + '</span>';
  var stroke = element.querySelector('.busy span');
  if (stroke && stroke.animate) {
    stroke.animate([{ left: '-30%' }, { left: '100%' }], { duration: 1000, easing: 'ease-in-out', iterations: Infinity });
  }
}));

// --- components/SpecTree.js
// The tree: the hub, the product shown, its line Products with Collapse all after its count, as VS Code has Collapse Folders on the line
// of the root of its tree, and its rows, `depth | kind | id | name | end`; a group is `v` open or `>` closed, a line that a search of the
// contents found is `line`, and the end is a count, or the status of an item with how far it is implemented after it, `approved partly`,
// and `contradicts` when it states a contradiction with a source
// The end of a row: a count, or the sign of a contradiction, if any, the sign of how far the item is implemented, if any, and the dot of its status
function rowEnd(end) {
  if (/^\d+$/.test(end)) {
    return '<span class="count">' + end + '</span>';
  }
  var words = end.split(' ').filter(function (word) { return word !== 'contradicts'; });
  return (/ contradicts$/.test(end) ? '<win-contradicts-sign></win-contradicts-sign>' : '') + (words[1] ? '<win-progress-sign state="' + escape(words[1]) + '"></win-progress-sign>' : '') + (end ? '<span class="dot ' + escape(words[0]) + '"></span>' : '');
}
customElements.define('win-spec-tree', component(function (element) {
  var selected = attribute(element, 'selected');
  var match = attribute(element, 'match');
  var collapse = 'Collapse all: the collections of the product, closed';
  function marked(text) {
    var safe = escape(text);
    return match ? safe.split(escape(match)).join('<mark>' + escape(match) + '</mark>') : safe;
  }
  var html = '<div class="row hub">' + icon('spec-hub') + '<span>Specifications Hub</span></div>' +
    '<div class="row products"><span>Products</span><span class="chip"><win-kind-tile kind="PRD"></win-kind-tile><span>' + escape(attribute(element, 'product')) +
    '</span>' + icon('twisty-open') + '</span><span class="end"><span class="count">' + escape(attribute(element, 'count')) + '</span>' +
    '<span class="collapse" role="button" title="' + collapse + '" aria-label="' + collapse + '">' + icon('collapse-all') + '</span></span></div>';
  rows(attribute(element, 'rows')).forEach(function (cells) {
    var depth = Number(cells[0]) || 0, kind = cells[1] || '', id = cells[2] || '', name = cells[3] || '', end = cells[4] || '';
    var pad = '<span class="indent" style="--depth: ' + depth + '"></span>';
    var tail = rowEnd(end);
    if (kind === 'line') {
      html += '<div class="row line">' + pad + '<span>' + marked(id) + '</span></div>';
    } else if (kind === 'v' || kind === '>') {
      html += '<div class="row group">' + pad + icon(kind === 'v' ? 'twisty-open' : 'twisty') + icon('folder') + '<span>' + marked(id) + '</span><span class="end">' + tail + '</span></div>';
    } else {
      html += '<div class="row item' + (id === selected ? ' selected' : '') + '">' + pad + '<win-kind-tile kind="' + escape(kind) + '"></win-kind-tile><span class="id">' +
        marked(id) + '</span><span class="name">' + marked(name) + '</span><span class="end">' + tail + '</span></div>';
    }
  });
  element.innerHTML = html;
}));

// SpecTree with the hub whole: a tree with `hub`, the name of the hub, is drawn by this, not by `win-spec-tree` above: the line of the hub, its name, and
// Collapse all, then its rows, `depth | kind | id | name | end | open`: a row `section` a head of the hub, `s` a kind of the Library, `dv` or `d>`
// a folder of a project open or closed and `file` a file of it, each with the component it is of as its name, `· Tabs`, `hit` a line of a file that the search by contents found, its number and its text, `v` or `>`
// a group open or closed, a section starred with `*` as its sixth cell, `rv` or `r>` a repository open or closed and `r` one with no project, greyed, `fv` or `f>` the topic of a rule set, its text alone, muted, with no icon, open or closed, and an item with `v` or `>` as its sixth cell, such as a product, or an entity with what it owns under it, one that opens, or with `-`, one that does not
// in a model where some do, which keeps the place of their arrow; `closed` names the sections drawn
// closed, and `selected` the row of the page open, by its ID, or by its kind and its ID when two share it; a click on a section, a group, or a
// product folds it, and Collapse all closes every row under the sections, the kinds of the Library aside; the kind tiles get their realm by kind
(function () {
  var ICON = {
    'spec-hub': '<path d="M8 2.2 14 5.2 8 8.2 2 5.2Z"/><path d="M2 8.2l6 3 6-3"/><path d="M2 11.2l6 3 6-3"/>',
    twisty: '<path d="M6 4l4 4-4 4"/>',
    'twisty-open': '<path d="M4 6l4 4 4-4"/>',
    folder: '<path d="M2 4.5a1 1 0 0 1 1-1h3l1.5 1.5H13a1 1 0 0 1 1 1V12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1Z"/>',
    repository: '<path d="M12.5 11.5H5A1.5 1.5 0 0 0 3.5 13V3.5A1.5 1.5 0 0 1 5 2h7.5v12H10"/><path d="M3.5 13A1.2 1.2 0 0 0 4.7 14H5.5"/><path d="M5.8 11.5v4l1.1-.9 1.1.9v-4"/>',
    file: '<path d="M4 2h5l3 3v8.5a.5.5 0 0 1-.5.5h-7a.5.5 0 0 1-.5-.5Z"/><path d="M9 2v3h3"/>',
    link: '<path d="M6.5 9.5 13 3M8.5 3H13v4.5"/><path d="M11 9.5v3a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-6a1 1 0 0 1 1-1h3"/>',
    'collapse-all': '<path d="M4.5 4.5V3a1 1 0 0 1 1-1H13a1 1 0 0 1 1 1v7.5a1 1 0 0 1-1 1h-1.5"/><rect x="2" y="4.5" width="9.5" height="9.5" rx="1"/><path d="M4.5 9.25h4.5"/>',
    'star-on': '<path d="M8 2.2l1.75 3.6 3.95.55-2.85 2.75.7 3.9L8 11.1 4.45 13l.7-3.9L2.3 6.35l3.95-.55Z" fill="currentColor"/>'
  };
  var REALM = { PRJ: 'project', CMP: 'project', CR: 'code', PSR: 'code', PJSR: 'code', RS: 'code' };

  function icon(name) {
    return '<svg class="i" viewBox="0 0 16 16" aria-hidden="true">' + (ICON[name] || '') + '</svg>';
  }
  function escape(text) {
    return String(text || '').replace(/[&<>"]/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]; });
  }
  function cells(text) {
    return String(text || '').split(';').map(function (row) { return row.trim(); }).filter(Boolean).map(function (row) {
      return row.split('|').map(function (cell) { return cell.trim(); });
    });
  }

  function draw(tree) {
    var selected = tree.getAttribute('selected') || '';
    var match = tree.getAttribute('match') || '';
    var closed = (tree.getAttribute('closed') || '').split(';').map(function (name) { return name.trim(); });
    function marked(text) {
      var safe = escape(text);
      return match ? safe.split(escape(match)).join('<mark>' + escape(match) + '</mark>') : safe;
    }
    function twisty(open) {
      return icon(open ? 'twisty-open' : 'twisty');
    }
    var collapse = 'Collapse all: every row under the sections of the hub closed';
    var html = '<div class="row hub" data-depth="-1">' + icon('spec-hub') + '<span>Specifications Hub</span><span class="hub-name">' + escape(tree.getAttribute('hub')) +
      '</span><span class="end"><span class="collapse" role="button" title="' + collapse + '" aria-label="' + collapse + '">' + icon('collapse-all') + '</span></span></div>';
    var project = '';
    cells(tree.getAttribute('rows')).forEach(function (row) {
      var depth = Number(row[0]) || 0, kind = row[1] || '', id = row[2] || '', name = row[3] || '', end = row[4] || '', open = row[5] || '';
      if (kind === 'PRJ') {
        project = id;
      }
      var pad = '<span class="indent" style="--depth: ' + depth + '"></span>';
      var tail = rowEnd(end);
      if (kind === 'section') {
        var shown = closed.indexOf(id) < 0;
        html += '<div class="row products section" data-depth="0" data-open="' + shown + '">' + twisty(shown) + '<span class="label">' + escape(id) +
          '</span><span class="end"><span class="count">' + escape(end) + '</span>' + (open === '*' ? '<span class="star on" title="Unstar ' + escape(id) + '">' + icon('star-on') + '</span>' : '') + '</span></div>';
      } else if (kind === 'rv' || kind === 'r>' || kind === 'r') {
        html += '<div class="row group repository' + (kind === 'r' ? ' bare' : '') + ('repository ' + id === selected ? ' selected' : '') + '" data-depth="' + depth + '"' + (kind === 'r' ? '' : ' data-open="' + (kind === 'rv') + '"') + '>' + pad +
          (kind === 'r' ? '<span class="no-arrow"></span>' : twisty(kind === 'rv')) + icon('repository') + '<span>' + marked(id) + '</span><span class="end">' + tail + '</span></div>';
      } else if (kind === 'fv' || kind === 'f>') {
        html += '<div class="row group topic" data-depth="' + depth + '" data-open="' + (kind === 'fv') + '">' + pad + twisty(kind === 'fv') +
          '<span>' + marked(id) + '</span><span class="end">' + tail + '</span></div>';
      } else if (kind === 'v' || kind === '>' || kind === 's') {
        html += '<div class="row group' + (kind !== 's' && id === selected ? ' selected' : '') + '" data-depth="' + depth + '" data-open="' + (kind !== '>') + '"' + (kind === 's' ? ' data-kind-of-library' : '') + '>' + pad + twisty(kind !== '>') + icon('folder') +
          '<span>' + marked(id) + '</span><span class="end">' + tail + '</span></div>';
      } else if (kind === 'pv' || kind === 'p>') {
        html += '<div class="row group part' + ('part ' + project + ' ' + id === selected ? ' selected' : '') + '" data-depth="' + depth + '" data-open="' + (kind === 'pv') + '">' + pad + twisty(kind === 'pv') +
          '<span>' + marked(id) + '</span><span class="name">' + escape(name) + '</span><span class="end">' + tail + '</span></div>';
      } else if (kind === 'dv' || kind === 'd>') {
        html += '<div class="row group dir' + (id === selected ? ' selected' : '') + '" data-depth="' + depth + '" data-open="' + (kind === 'dv') + '">' + pad + twisty(kind === 'dv') + icon('folder') +
          '<span>' + marked(id) + '</span>' + (name ? '<span class="cmp">· ' + escape(name) + '</span>' : '') + '<span class="end"></span></div>';
      } else if (kind === 'file') {
        html += '<div class="row item file' + (id === selected ? ' selected' : '') + '" data-depth="' + depth + '">' + pad + icon('file') + '<span>' + marked(id) + '</span>' +
          (name ? '<span class="cmp">· ' + escape(name) + '</span>' : '') + '<span class="end"></span></div>';
      } else if (kind === 'hit') {
        html += '<div class="row hit" data-depth="' + depth + '" title="Opens the file at line ' + escape(id) + '">' + pad + '<span class="lno">' + escape(id) + '</span><span>' + marked(name) + '</span></div>';
      } else if (kind === 'RS-psr' || kind === 'RS-pjsr') {
        html += '<div class="row item empty' + (kind + ' ' + id === selected ? ' selected' : '') + '" data-depth="' + depth + '" data-key="' + escape(kind + ' ' + id) + '">' + pad + '<win-kind-tile kind="RS"></win-kind-tile><span class="id">' +
          escape(id) + '</span><span class="name">' + escape(name) + '</span><span class="end"></span></div>';
      } else {
        var opens = open === 'v' || open === '>';
        var counts = (row[6] || '').split('/'), marks = '';
        if (counts[0] && counts[0] !== '0') {
          marks += '<span class="mark q" data-scope="' + escape(id) + '" data-tab="Open questions" title="The open questions of ' + escape(id) + ' in the panel">?' + escape(counts[0]) + '</span>';
        }
        if (counts[1] && counts[1] !== '0') {
          marks += '<span class="mark p" data-scope="' + escape(id) + '" data-tab="Format errors" title="The format errors of ' + escape(id) + ' in the panel">!' + escape(counts[1]) + '</span>';
        }
        tail = marks + tail;
        html += '<div class="row item' + (id === selected || kind + ' ' + id === selected ? ' selected' : '') + '" data-depth="' + depth + '" data-key="' + escape(kind + ' ' + id) + '"' + (opens ? ' data-open="' + (open === 'v') + '"' : '') + '>' + pad +
          (opens ? twisty(open === 'v') : open === '-' ? '<span class="no-arrow"></span>' : '') + '<win-kind-tile kind="' + escape(kind) + '"></win-kind-tile><span class="id">' + marked(id) + '</span><span class="name">' + marked(name) +
          '</span><span class="end">' + tail + '</span></div>';
      }
    });
    tree.innerHTML = html;
    // `hover` draws the row of that ID as under the pointer, its Collapse and its star shown
    var hover = tree.getAttribute('hover');
    if (hover) {
      Array.prototype.forEach.call(tree.querySelectorAll('.row'), function (row) {
        var named = row.querySelector('.id, .label, span:not(.indent)');
        if (named && named.textContent.trim() === hover) {
          row.classList.add('hover');
        }
      });
    }
    show(tree);
    tree.addEventListener('click', function (event) {
      if (event.target.closest('.collapse')) {
        Array.prototype.forEach.call(tree.querySelectorAll('.row[data-open]'), function (row) {
          set(row, row.getAttribute('data-depth') === '0' || row.hasAttribute('data-kind-of-library'));
        });
        show(tree);
        return;
      }
      var mark = event.target.closest('.mark');
      if (mark) {
        scope(panelOf(tree.closest('win-frame')), mark.getAttribute('data-scope'), mark.getAttribute('data-tab'));
        return;
      }
      var component = event.target.closest('.row.item');
      if (component && /^CMP /.test(component.getAttribute('data-key') || '')) {
        line(tree, component);
        return;
      }
      var row = event.target.closest('.row[data-open]');
      if (row) {
        set(row, row.getAttribute('data-open') !== 'true');
        show(tree);
      }
    });
  }

  function set(row, open) {
    row.setAttribute('data-open', String(open));
    var svg = row.querySelector(':scope > svg.i');
    if (svg) {
      svg.innerHTML = ICON[open ? 'twisty-open' : 'twisty'];
    }
  }

  // A component is a line of `## Components`, never a file: its row selected, and its line on the page of the architecture marked and scrolled to
  function line(tree, row) {
    Array.prototype.forEach.call(tree.querySelectorAll('.row.selected'), function (other) { other.classList.remove('selected'); });
    row.classList.add('selected');
    var name = row.getAttribute('data-key').slice(4) + ',';
    var frame = tree.closest('win-frame') || document;
    Array.prototype.forEach.call(frame.querySelectorAll('win-page-section li'), function (item) {
      var hit = item.textContent.trim().indexOf(name) === 0;
      item.classList.toggle('hit', hit);
      if (hit) {
        item.scrollIntoView({ block: 'nearest' });
      }
    });
  }

  // Each row shown unless a section, a group, or a product above it, of a lower depth, is closed
  function show(tree) {
    var closedAt = null;
    Array.prototype.forEach.call(tree.querySelectorAll('.row'), function (row) {
      var depth = Number(row.getAttribute('data-depth'));
      if (closedAt !== null && depth > closedAt) {
        row.hidden = true;
        return;
      }
      closedAt = null;
      row.hidden = false;
      if (row.getAttribute('data-open') === 'false') {
        closedAt = depth;
      }
    });
    folds(tree);
  }

  // Whether a row stays open when what is over it collapses: a section and a kind of the Library
  function stays(row) {
    return row.classList.contains('section') || row.hasAttribute('data-kind-of-library');
  }

  // The rows under a row, deeper than it, up to the next of its depth or less
  function under(rows, at) {
    var depth = Number(rows[at].getAttribute('data-depth')), below = [];
    for (var i = at + 1; i < rows.length && Number(rows[i].getAttribute('data-depth')) > depth; i++) {
      below.push(rows[i]);
    }
    return below;
  }

  // Collapse on each open row with an open row under it, before its star, shown while the pointer is over the row; a click closes the row,
  // but a section or a kind of the Library, and every row under it
  function folds(tree) {
    var rows = Array.prototype.slice.call(tree.querySelectorAll('.row'));
    rows.forEach(function (row, at) {
      var old = row.querySelector('.end > .fold');
      if (old) {
        old.remove();
      }
      if (row.getAttribute('data-open') !== 'true' || row.hidden) {
        return;
      }
      var openUnder = under(rows, at).some(function (below) { return below.getAttribute('data-open') === 'true' && !stays(below); });
      var end = row.querySelector('.end');
      if (!openUnder || !end) {
        return;
      }
      var name = (row.querySelector('.id, .label, span:not(.indent)') || row).textContent.trim();
      var fold = document.createElement('span');
      fold.className = 'fold';
      fold.setAttribute('role', 'button');
      fold.title = 'Collapse ' + name + ': it and every row under it closed';
      fold.setAttribute('aria-label', fold.title);
      fold.innerHTML = icon('collapse-all');
      fold.addEventListener('click', function (event) {
        event.stopPropagation();
        if (!stays(row)) {
          set(row, false);
        }
        under(rows, at).forEach(function (below) {
          if (below.hasAttribute('data-open') && !stays(below)) {
            set(below, false);
          }
        });
        show(tree);
      });
      end.insertBefore(fold, end.querySelector('.star'));
    });
  }

  function realms() {
    Array.prototype.forEach.call(document.querySelectorAll('win-kind-tile'), function (tile) {
      var realm = REALM[tile.getAttribute('kind')];
      if (realm) {
        tile.setAttribute('realm', realm);
      }
    });
  }

  // The panel of the hub, whatever the tree shows: its lines of each tab kept whole in `data-problems` and `data-questions`, each starting
  // with its specification, `uspecs › ...` for a format error, or in its first cell, Where, `uspecs | Q-1 | ...` for an open question; the filter of each tab, `data-filter-problems` and `data-filter-questions`, a text that the
  // analyst types, or that a count of a row of the tree writes, `uspecs › `: a name and `›` take the lines of that specification alone, as
  // they start, and the text after it, or a text with no `›`, the lines that hold it, case aside
  function panelOf(frame) {
    return frame ? frame.querySelector('win-panel[data-problems]') : null;
  }
  function key(tab) {
    return tab === 'Format errors' ? 'problems' : tab === 'Code issues' ? 'issues' : 'questions';
  }
  // A line by its cells: its specification its first cell, Where, or before `›` in it, as a format error has it
  function matches(row, filter) {
    var line = row.join(' ');
    var at = filter.indexOf('›');
    var spec = at < 0 ? '' : filter.slice(0, at).trim();
    var rest = (at < 0 ? filter : filter.slice(at + 1)).trim().toLowerCase();
    return (!spec || String(row[0]).trim() === spec || line.indexOf(spec + ' › ') === 0) && (!rest || line.toLowerCase().indexOf(rest) >= 0);
  }
  function apply(panel) {
    var tab = panel.getAttribute('tab');
    var all = cells(panel.getAttribute('data-' + key(tab)));
    var filter = panel.getAttribute('data-filter-' + key(tab)) || '';
    var shown = 0;
    Array.prototype.forEach.call(panel.querySelectorAll('.lines .line'), function (line, index) {
      var hit = matches(all[index] || [], filter);
      line.hidden = !hit;
      shown += hit ? 1 : 0;
    });
    var count = panel.querySelector('.head .tab.on .count');
    if (count) {
      count.textContent = filter ? shown + ' of ' + all.length : String(all.length);
    }
  }
  function render(panel, tab) {
    panel.setAttribute('tab', tab);
    panel.setAttribute('lines', panel.getAttribute('data-' + key(tab)));
    delete panel.dataset.drawn;
    var parent = panel.parentNode, next = panel.nextSibling;
    parent.removeChild(panel);
    parent.insertBefore(panel, next);
    var bar = panel.querySelector('.bar');
    if (bar) {
      Array.prototype.forEach.call(bar.querySelectorAll('.box'), function (box) { box.remove(); });
      var input = document.createElement('input');
      input.className = 'filter';
      input.placeholder = 'Filter, e.g. uspecs › BR-11';
      input.value = panel.getAttribute('data-filter-' + key(tab)) || '';
      input.addEventListener('input', function () {
        panel.setAttribute('data-filter-' + key(tab), input.value);
        apply(panel);
      });
      bar.appendChild(input);
    }
    apply(panel);
  }
  // A count of a row: its tab, with the name of the row and `› ` in its filter
  function scope(panel, name, tab) {
    if (!panel) {
      return;
    }
    panel.setAttribute('data-filter-' + key(tab), name + ' › ');
    render(panel, tab);
    var input = panel.querySelector('input.filter');
    if (input) {
      input.focus();
      input.setSelectionRange(input.value.length, input.value.length);
    }
  }
  function panels() {
    Array.prototype.forEach.call(document.querySelectorAll('win-panel[data-problems]'), function (panel) {
      render(panel, panel.getAttribute('tab') || 'Format errors');
      panel.addEventListener('click', function (event) {
        var tab = event.target.closest('.head .tab');
        if (tab && tab.textContent.indexOf('Output') < 0) {
          render(panel, ['Format errors', 'Code issues', 'Open questions'].filter(function (name) { return tab.textContent.indexOf(name) === 0; })[0] || 'Open questions');
        }
      });
    });
  }

  function start() {
    Array.prototype.forEach.call(document.querySelectorAll('win-spec-tree[hub]'), draw);
    realms();
    panels();
  }
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start);
  } else {
    start();
  }
})();

// --- components/StatusBadge.js
// A status, a word in its colour, or, with `label`, the words that say it, such as `back to 3` for the status `back`
customElements.define('win-status-badge', component(function (element) {
  element.textContent = attribute(element, 'label') || attribute(element, 'status');
}));

// --- components/TraceLinks.js
// What an item links, its upstreams or the items it names, as `heading` says, `context | kind | ID | name`
customElements.define('win-trace-links', component(function (element) {
  var cells = rows(attribute(element, 'links'));
  element.innerHTML = section(attribute(element, 'heading'), String(cells.length), '<table><tr><th>Context</th><th>ID</th><th>Name</th></tr>' + cells.map(function (row) {
    return '<tr><td class="context">' + escape(row[0]) + '</td><td>' + rich('[' + row[1] + '] ' + row[2]) + '</td><td>' + escape(row[3]) + '</td></tr>';
  }).join('') + '</table>');
}));

// --- components/UseCaseConditions.js
// The conditions of a use case, `name | text`: its precondition and its guarantees, each by a dot, the one of the success guarantee green
customElements.define('win-uc-conditions', component(function (element) {
  element.innerHTML = '<dl>' + rows(attribute(element, 'rows')).map(function (cells) {
    return '<dt' + (/^success/i.test(cells[0]) ? ' class="success"' : '') + '>' + escape(cells[0]) + '</dt><dd>' + prose(cells[1] || '') + '</dd>';
  }).join('') + '</dl>';
}));

// --- components/UseCasePath.js
// A path of a use case, as a card: `path`, its label, `main` for the main one, `condition`, `upstreams`, `at`, the step where it starts,
// `*` for any step, `progress`, how far it is implemented, and `progress-tip`, the Scenarios that check it, `ending`, success, fail, or back, `back-to`, `applies-in`, `applies-when`, and its `steps`, `label | text | interaction contexts |
// outcomes | channels`, the channels last, `{Kiosk}`, only those of a step that names them, in whose text `// TODO(Maxim):` marks an open question of before 0.35; `questions`, its open questions and its decisions, after
// its steps, `question | …` or `decision | …`, as an item body has them; on the main path, `branches`, its extensions, `step | label | ending |
// back to | condition`, a chip each under the step where it starts, those of `*` in its head, coloured by how it ends. A click on a chip
// goes to the card of its extension, unfolded, and one on the head of a path folds it, or unfolds it
customElements.define('win-uc-path', component(function (element) {
  var main = element.hasAttribute('main');
  var ending = attribute(element, 'ending');
  var at = attribute(element, 'at');
  var steps = rows(attribute(element, 'steps'));
  var branches = rows(attribute(element, 'branches'));
  function chip(cells) {
    var how = cells[2] === 'back' ? '↩ ' + cells[3] : cells[2] === 'fail' ? '✕' : '✓';
    var tip = cells[1] + ' ' + (cells[4] || '') + ': ' + (cells[2] === 'back' ? 'back to step ' + cells[3] : cells[2]);
    return '<a class="branch ' + escape(cells[2]) + '" data-path="' + escape(cells[1]) + '" title="' + escape(tip) + '"><b>' + escape(cells[1]) + '</b> ' + escape(how) + '</a>';
  }
  function from(step) {
    return branches.filter(function (cells) { return cells[0] === step; });
  }
  var any = from('*');
  var counted = steps.length + ' ' + (steps.length === 1 ? 'step' : 'steps');
  element.innerHTML = '<div class="head"><span class="tw" role="button" tabindex="0" aria-expanded="' + !element.hasAttribute('collapsed') + '" aria-label="Fold the path">' +
    icon('twisty-open') + '</span><span class="label">' + escape(attribute(element, 'path')) + '</span>' +
    (attribute(element, 'condition') ? '<span class="cond">' + prose(attribute(element, 'condition')) + '</span>' : '') +
    (attribute(element, 'upstreams') ? '<span class="ups">(' + prose(attribute(element, 'upstreams')) + ')</span>' : '') +
    (any.length ? '<span class="anystep">at any step ' + any.map(chip).join('') + '</span>' : '') +
    (attribute(element, 'progress') ? '<win-progress-sign state="' + escape(attribute(element, 'progress')) + '" tip="' + escape(attribute(element, 'progress-tip')) + '"></win-progress-sign>' : '') +
    '<span class="at">' + (main ? counted : at === '*' ? 'at any step' : 'at step ' + escape(at)) + '</span>' +
    '<win-status-badge status="' + escape(ending) + '"' + (ending === 'back' ? ' label="back to ' + escape(attribute(element, 'back-to')) + '"' : '') + '></win-status-badge></div>' +
    (attribute(element, 'applies-in') ? '<div class="applies">applies in ' + prose(attribute(element, 'applies-in')) + '</div>' : '') +
    (attribute(element, 'applies-when') ? '<div class="applies">applies when ' + prose(attribute(element, 'applies-when')) + '</div>' : '') +
    '<ol>' + steps.map(function (cells) {
      var contexts = list((cells[2] || '').split(',').join(';'));
      var meta = (cells[4] ? '<span>on ' + prose(cells[4]) + '</span>' : '') +
        (contexts.length ? '<span>in ' + contexts.map(function (context) { return rich('[IC] ' + context); }).join(' ') + '</span>' : '') +
        (cells[3] ? '<span>outcome ' + prose(cells[3]) + '</span>' : '');
      var starting = from(cells[0]);
      return '<li data-step="' + escape(cells[0]) + '"><span class="n">' + escape(cells[0]) + '</span><span class="text">' + prose(cells[1] || '') + '</span>' +
        (meta ? '<span class="meta">' + meta + '</span>' : '') + (starting.length ? '<span class="branches">' + starting.map(chip).join('') + '</span>' : '') + '</li>';
    }).join('') + '</ol>' + rows(attribute(element, 'questions')).map(function (cells) {
      return cells[0] === 'decision' ? openDecision(cells.slice(1)) : openQuestion(cells.slice(1));
    }).join('');
  element.addEventListener('click', function (event) {
    var link = event.target.closest('.branch');
    if (link) {
      var target = null;
      scroller(element).querySelectorAll('win-uc-path').forEach(function (path) {
        if (path.getAttribute('path') === link.getAttribute('data-path')) {
          target = path;
        }
      });
      if (target) {
        fold(target, false);
        go(element, target);
      }
      return;
    }
    if (event.target.closest('.head') && event.target.closest('win-uc-path') === element) {
      fold(element, !element.hasAttribute('collapsed'));
    }
  });
  element.querySelector('.head').addEventListener('keydown', function (event) {
    if ((event.key === 'Enter' || event.key === ' ') && event.target.closest('.tw')) {
      event.preventDefault();
      fold(element, !element.hasAttribute('collapsed'));
    }
  });
}));

// --- components/UseCaseSubhead.js
// The heading of the extensions of a use case, under its main path: `heading`, its `count`, and a `hint`
customElements.define('win-uc-subhead', component(function (element) {
  element.innerHTML = '<h3>' + escape(attribute(element, 'heading')) + '</h3><span class="count">' + escape(attribute(element, 'count')) + '</span>' +
    (attribute(element, 'hint') ? '<span class="hint">' + escape(attribute(element, 'hint')) + '</span>' : '');
}));

// --- components/Worksets.js
// The bar of the tree, what filters what the tree shows: Starred only, the worksets, their menu, and a new one
customElements.define('win-worksets', component(function (element) {
  var active = attribute(element, 'active');
  element.innerHTML = '<span class="btn' + (element.hasAttribute('starred') ? ' on' : '') + '">' +
    icon(element.hasAttribute('starred') ? 'star-on' : 'star') + '</span><span class="sep"></span>' +
    list(attribute(element, 'sets')).map(function (name) {
      return '<span class="set' + (name === active ? ' on' : '') + '">' + escape(name) + '</span>';
    }).join('') +
    '<span class="btn menu">Worksets <span class="count">' + escape(attribute(element, 'count', '0')) + '</span>' + icon('twisty-open') + '</span><span class="btn">' + icon('plus') + '</span>';
}));

// --- components/ZoomBubble.js
// The zoom of the window at its top right, `zoom` in percent: its value, Zoom out, Zoom in, by the steps of a browser, and Reset. In a frame
// it zooms what the frame shows, and the wheel with Ctrl over the frame does too, but over a diagram. Drawn, it stays, not for a moment
customElements.define('win-zoom-bubble', component(function (element) {
  var STEPS = [50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300];
  var zoom = Number(attribute(element, 'zoom', '100'));
  element.innerHTML = '<span class="n"></span>' +
    '<span class="btn minus" role="button" title="Zoom out (Ctrl+-)">' + icon('minus') + '</span>' +
    '<span class="btn plus" role="button" title="Zoom in (Ctrl++)">' + icon('plus') + '</span>' +
    '<span class="reset" role="button" title="Back to 100% (Ctrl+0)">Reset</span>';
  function show() {
    element.querySelector('.n').textContent = zoom + '%';
    var frame = element.closest('win-frame');
    if (!frame) return;
    frame.style.gridTemplateRows = 'calc(var(--titlebar-h) * ' + zoom / 100 + ') minmax(0, 1fr)';
    frame.querySelectorAll(':scope > .header, :scope > .body').forEach(function (part) { part.style.zoom = zoom / 100; });
    element.style.zoom = zoom / 100;
  }
  function step(by) {
    var next = by > 0 ? STEPS.filter(function (one) { return one > zoom; })[0] : STEPS.filter(function (one) { return one < zoom; }).pop();
    zoom = by ? next || zoom : 100;
    show();
  }
  element.querySelector('.minus').addEventListener('click', function () { step(-1); });
  element.querySelector('.plus').addEventListener('click', function () { step(1); });
  element.querySelector('.reset').addEventListener('click', function () { step(0); });
  // Once the frame is drawn
  whenParsed(function () {
    setTimeout(function () {
      show();
      var frame = element.closest('win-frame');
      if (frame) {
        frame.addEventListener('wheel', function (event) {
          if ((!event.ctrlKey && !event.metaKey) || event.target.closest('win-diagram, win-er-preview > .view, win-er-diagram, win-drawing')) return;
          event.preventDefault();
          step(event.deltaY < 0 ? 1 : -1);
        }, { passive: false });
      }
    }, 50);
  });
}));
})();
