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
