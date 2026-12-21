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
