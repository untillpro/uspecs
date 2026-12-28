// The head of a page: the kind line, the ID and the name, its status, how far it is implemented, `progress`, with its count,
// `progress-count`, the sources that it contradicts, `contradicts`, and its star, its description, and its fields, `label | value`
customElements.define('win-item-header', component(function (element) {
  var place = rows(attribute(element, 'place'))[0];
  var kind = attribute(element, 'kind');
  var version = attribute(element, 'version');
  var status = attribute(element, 'status');
  element.innerHTML = '<div class="kindline">' + (kind === 'folder' || kind === 'dir' ? icon('folder') : kind === 'file' || kind === 'repository' ? icon(kind) : '<win-kind-tile kind="' + escape(kind) + '"></win-kind-tile>') +
    '<span>' + escape(attribute(element, 'kind-name')) + '</span>' +
    (place ? '<span class="chip"><win-kind-tile kind="' + escape(place[0]) + '"></win-kind-tile><span>' + escape(place[1]) + '</span></span>' : '') +
    (attribute(element, 'product') ? '<span>· ' + escape(attribute(element, 'product')) + '</span>' : '') +
    (version ? '<span>· SpecsHub ' + escape(version) + '</span>' : '') +
    '<span class="file">' + escape(attribute(element, 'file')) + '</span></div>' +
    '<h1><span class="id">' + escape(attribute(element, 'item')) + '</span><span class="name">' + escape(attribute(element, 'name')) + '</span>' +
    (status ? '<win-status-badge status="' + escape(status) + '"></win-status-badge>' : '') +
    (element.hasAttribute('progress') ? '<span class="progress"><win-progress-sign state="' + escape(attribute(element, 'progress')) + '"></win-progress-sign>' +
      escape(attribute(element, 'progress-count')) + '</span>' : '') +
    (element.hasAttribute('contradicts') ? '<win-contradicts-sign of="' + escape(attribute(element, 'contradicts')) + '"></win-contradicts-sign>' : '') +
    '<span class="acts">' + (element.hasAttribute('action') ? '<span class="btn">' + icon('popout') + escape(attribute(element, 'action')) + '</span>' : '') +
    (kind === 'dir' || kind === 'file' ? '' : '<span class="star' + (element.hasAttribute('starred') ? ' on' : '') + '">' + icon(element.hasAttribute('starred') ? 'star-on' : 'star') + '</span>') + '</span></h1>' +
    (attribute(element, 'description') ? '<p class="desc">' + rich(attribute(element, 'description')) + '</p>' : '') +
    '<dl>' + rows(attribute(element, 'fields')).map(function (cells) {
      return '<dt>' + escape(cells[0]) + '</dt><dd>' + rich(cells[1] || '') + '</dd>';
    }).join('') + '</dl>';
}));
