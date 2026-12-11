// The parts of an interaction context, `component | does | steps | shows`
customElements.define('win-parts-table', component(function (element) {
  var cells = rows(attribute(element, 'parts'));
  element.innerHTML = section('Parts', String(cells.length), '<table><tr><th>Component</th><th>Does</th><th>Steps</th><th>Shows</th></tr>' + cells.map(function (row) {
    return '<tr><td>' + rich('[CMP] ' + row[0]) + '</td><td class="does">' + escape(row[1]) + '</td><td class="steps">' + rich(row[2] || '') + '</td><td>' + rich(row[3] || '') + '</td></tr>';
  }).join('') + '</table>');
}));
