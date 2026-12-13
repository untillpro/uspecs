// A kind tile: the letters of the kind of an item, in the colours of its realm
customElements.define('win-kind-tile', component(function (element) {
  element.textContent = attribute(element, 'kind');
}));
