// The links of an item, `context | kind | ID | name | upstream`
customElements.define('win-trace-links', component(function (element) {
  var cells = rows(attribute(element, 'links'));
  element.innerHTML = section('Links', String(cells.length), '<table><tr><th>Context</th><th>ID</th><th>Name</th><th>Upstream</th></tr>' + cells.map(function (row) {
    return '<tr><td class="context">' + escape(row[0]) + '</td><td>' + rich('[' + row[1] + '] ' + row[2]) + '</td><td>' + escape(row[3]) + '</td><td class="upstream">' + escape(row[4]) + '</td></tr>';
  }).join('') + '</table>');
}));
