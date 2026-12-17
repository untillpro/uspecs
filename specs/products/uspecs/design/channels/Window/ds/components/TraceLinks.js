// What an item links, its upstreams or the items it names, as `heading` says, `context | kind | ID | name`
customElements.define('win-trace-links', component(function (element) {
  var cells = rows(attribute(element, 'links'));
  element.innerHTML = section(attribute(element, 'heading'), String(cells.length), '<table><tr><th>Context</th><th>ID</th><th>Name</th></tr>' + cells.map(function (row) {
    return '<tr><td class="context">' + escape(row[0]) + '</td><td>' + rich('[' + row[1] + '] ' + row[2]) + '</td><td>' + escape(row[3]) + '</td></tr>';
  }).join('') + '</table>');
}));
