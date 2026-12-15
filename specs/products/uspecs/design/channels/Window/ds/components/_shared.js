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
  file: '<path d="M4 2h5l3 3v8.5a.5.5 0 0 1-.5.5h-7a.5.5 0 0 1-.5-.5Z"/><path d="M9 2v3h3"/>',
  warning: '<path d="M8 2.5 14 13H2Z"/><path d="M8 6.5v3M8 11.2v.3"/>',
  popout: '<path d="M7 3.5H3.5a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1V9"/><path d="M9.5 2.5h4v4M13.5 2.5 8 8"/>',
  key: '<circle cx="5" cy="8" r="2.6"/><path d="M7.6 8h6.4"/><path d="M12 8v2.2"/><path d="M14 8v1.6"/>',
  info: '<circle cx="8" cy="8" r="6"/><path d="M8 7.3v4M8 4.8v.1"/>',
  check: '<path d="M3 8.5l3 3 7-7"/>',
  minimize: '<path d="M3.5 8h9"/>',
  maximize: '<rect x="3.5" y="3.5" width="9" height="9" rx=".5"/>'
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

// A text of a step: `{UC-4}` a link, a word in backticks code, and `// TODO(Maxim):` the mark of an open question
function prose(text) {
  var at = text.indexOf('// TODO');
  var html = escape(at < 0 ? text : text.slice(0, at)).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\{([^}]+)\}/g, '<span class="ref">$1</span>');
  if (at < 0) {
    return html;
  }
  var mark = /^(\/\/ TODO(?:\([^)]*\))?:?)\s*([\s\S]*)$/.exec(text.slice(at));
  return html + '<span class="todo">' + escape(mark[1]) + '</span> ' + prose(mark[2]);
}

// The page of the editor that holds an element, which scrolls, or the document, for an element drawn alone
function scroller(element) {
  return element.closest('.page') || document.scrollingElement;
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
