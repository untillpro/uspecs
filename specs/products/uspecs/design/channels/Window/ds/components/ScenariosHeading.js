// The heading of the Scenarios on the page of a Feature, with their `count`
customElements.define('win-scenarios-heading', component(function (element) {
  element.innerHTML = section('Scenarios', attribute(element, 'count'), '');
}));
