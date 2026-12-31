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
