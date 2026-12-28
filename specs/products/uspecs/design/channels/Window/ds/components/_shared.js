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
