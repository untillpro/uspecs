// The heading of the extensions of a use case, under its main path: `heading`, its `count`, and a `hint`
customElements.define('win-uc-subhead', component(function (element) {
  element.innerHTML = '<h3>' + escape(attribute(element, 'heading')) + '</h3><span class="count">' + escape(attribute(element, 'count')) + '</span>' +
    (attribute(element, 'hint') ? '<span class="hint">' + escape(attribute(element, 'hint')) + '</span>' : '');
}));
