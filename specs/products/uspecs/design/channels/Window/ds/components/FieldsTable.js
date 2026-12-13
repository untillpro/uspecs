// The fields of a model element, `field | type | note`, its identity first, the key of the table
customElements.define('win-fields-table', component(function (element) {
  var cells = rows(attribute(element, 'fields'));
  element.innerHTML = section('Fields', String(cells.length), '<table><tr><th>Field</th><th>Type</th><th>Note</th></tr>' + cells.map(function (row, index) {
    return '<tr><td class="field">' + (index === 0 && element.hasAttribute('identity') ? icon('key') : '') + escape(row[0]) + '</td><td>' + rich(row[1] || '') + '</td><td class="note">' + rich(row[2] || '') + '</td></tr>';
  }).join('') + '</table>');
}));
