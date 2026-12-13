// A section of a page that lists items or groups: its title, its count, its head, and its rows; None when it has none
customElements.define('win-item-table', component(function (element) {
  var cells = rows(attribute(element, 'rows'));
  var head = list(attribute(element, 'head').split('|').join(';'));
  element.innerHTML = section(attribute(element, 'heading'), element.hasAttribute('count') ? attribute(element, 'count') : String(cells.length),
    cells.length ? table(head, cells) : '<p class="none">None.</p>');
}));
