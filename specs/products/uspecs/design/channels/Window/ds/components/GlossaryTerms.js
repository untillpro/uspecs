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
