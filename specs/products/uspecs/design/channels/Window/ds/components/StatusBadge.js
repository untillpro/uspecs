// A status, a word in its colour, or, with `label`, the words that say it, such as `back to 3` for the status `back`
customElements.define('win-status-badge', component(function (element) {
  element.textContent = attribute(element, 'label') || attribute(element, 'status');
}));
