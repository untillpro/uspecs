// The bar of the tree, what filters what the tree shows: Starred only, the worksets, their menu, and a new one
customElements.define('win-worksets', component(function (element) {
  var active = attribute(element, 'active');
  element.innerHTML = '<span class="btn' + (element.hasAttribute('starred') ? ' on' : '') + '">' +
    icon(element.hasAttribute('starred') ? 'star-on' : 'star') + '</span><span class="sep"></span>' +
    list(attribute(element, 'sets')).map(function (name) {
      return '<span class="set' + (name === active ? ' on' : '') + '">' + escape(name) + '</span>';
    }).join('') +
    '<span class="btn menu">Worksets <span class="count">' + escape(attribute(element, 'count', '0')) + '</span>' + icon('twisty-open') + '</span><span class="btn">' + icon('plus') + '</span>';
}));
