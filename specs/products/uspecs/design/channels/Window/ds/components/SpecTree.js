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
