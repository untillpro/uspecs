// The tabs of the editor, `kind | label`, the kind `folder` for a group and `repository` for a repository, a third cell `preview` for the preview tab, and the breadcrumbs
// under them
customElements.define('win-editor-tabs', component(function (element) {
  var active = attribute(element, 'active');
  element.innerHTML = '<div class="tabs">' + rows(attribute(element, 'tabs')).map(function (cells) {
    var on = cells[1] === active;
    var mark = cells[0] === 'folder' || cells[0] === 'repository' ? icon(cells[0]) : '<win-kind-tile kind="' + escape(cells[0]) + '"></win-kind-tile>';
    return '<span class="tab' + (on ? ' on' : '') + (cells[2] === 'preview' ? ' preview' : '') + '">' + mark + '<span>' +
      escape(cells[1]) + '</span>' + (on ? icon('close') : '') + '</span>';
  }).join('') + '</div><div class="crumbs">' + list(attribute(element, 'crumbs')).map(function (crumb, index, all) {
    return '<span' + (index === all.length - 1 ? ' class="last"' : '') + '>' + escape(crumb) + '</span>';
  }).join(icon('twisty')) + '</div>';
}));
