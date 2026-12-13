// A requirement of a use case, a rule of an element, or a grant of an access rule, as a card in the section of what holds it, which
// draws the heading: `item` and `kind`, its kind tile, `R` when none, `name`, `status`, `at`, where it applies, `text`, its statement,
// its fields, `label | value`, and its body, `blocks`, as <win-item-body> takes them
customElements.define('win-requirement-card', component(function (element) {
  var status = attribute(element, 'status');
  var blocks = attribute(element, 'blocks');
  element.innerHTML = '<div class="card"><div class="head">' + rich('[' + attribute(element, 'kind', 'R') + '] ' + attribute(element, 'item')) +
    '<span class="name">' + escape(attribute(element, 'name')) + '</span>' +
    (status ? '<win-status-badge status="' + escape(status) + '"></win-status-badge>' : '') +
    (attribute(element, 'at') ? '<span class="at">at ' + rich(attribute(element, 'at')) + '</span>' : '') + '</div>' +
    (attribute(element, 'text') ? '<p class="text">' + rich(attribute(element, 'text')) + '</p>' : '') +
    '<dl>' + rows(attribute(element, 'fields')).map(function (cells) {
      return '<dt>' + escape(cells[0]) + '</dt><dd>' + rich(cells[1] || '') + '</dd>';
    }).join('') + '</dl>' +
    (blocks ? '<win-item-body blocks="' + escape(blocks) + '"></win-item-body>' : '') + '</div>';
}));
