// The conditions of a use case, `name | text`: its precondition and its guarantees, each by a dot, the one of the success guarantee green
customElements.define('win-uc-conditions', component(function (element) {
  element.innerHTML = '<dl>' + rows(attribute(element, 'rows')).map(function (cells) {
    return '<dt' + (/^success/i.test(cells[0]) ? ' class="success"' : '') + '>' + escape(cells[0]) + '</dt><dd>' + prose(cells[1] || '') + '</dd>';
  }).join('') + '</dl>';
}));
