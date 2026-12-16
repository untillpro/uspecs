// The panel under the editor: its tabs, the bar of the one open, and its lines; the open questions, `item | kind | who | question`, the problems,
// `place | rule | message`, or the log, `time | level | message`
customElements.define('win-panel', component(function (element) {
  var tab = attribute(element, 'tab', 'Open questions');
  var cells = rows(attribute(element, 'lines'));
  var bar = tab === 'Output'
    ? segment(['This run', 'Last hour', 'Today', '7 days'], 'This run') + '<span class="label">Levels</span>' + segment(['All', 'Warnings', 'Errors'], 'All') + '<span class="btn">Copy</span>'
    : tab === 'Open questions'
      ? '<span class="label">Who</span>' + segment(['All', 'Maxim'], attribute(element, 'who', 'All')) + '<span class="box">' + icon('filter') + '<span class="hint">Filter</span></span>'
      : '';
  element.innerHTML = '<div class="head">' + ['Problems', 'Open questions', 'Output'].map(function (name) {
    return '<span class="tab' + (name === tab ? ' on' : '') + '">' + escape(name) + (name !== 'Output' && name === tab ? ' <span class="count">' + cells.length + '</span>' : '') + '</span>';
  }).join('') + '<span class="bar">' + bar + '</span>' + icon('close') + '</div><div class="lines">' + cells.map(function (row) {
    var level = tab === 'Output' ? ' ' + escape(String(row[1]).toLowerCase()) : '';
    return '<div class="line' + level + '">' + row.map(function (cell, index) {
      return '<span class="c' + index + '">' + rich(cell) + '</span>';
    }).join('') + '</div>';
  }).join('') + '</div>';
}));
