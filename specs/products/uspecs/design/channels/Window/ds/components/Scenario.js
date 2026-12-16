// A Scenario on the page of its Feature: `item`, its ID, its `name`, its `status`, how far it is implemented, `progress`, what it
// `verifies`, and its `steps`, as the components of these two take them
customElements.define('win-scenario', component(function (element) {
  element.innerHTML = '<h3 class="title">' + rich('[SC] ' + attribute(element, 'item')) + '<span>' + escape(attribute(element, 'name')) + '</span>' +
    '<win-status-badge status="' + escape(attribute(element, 'status')) + '"></win-status-badge>' +
    (element.hasAttribute('progress') ? '<win-progress-sign state="' + escape(attribute(element, 'progress')) + '"></win-progress-sign>' : '') + '</h3>' +
    (element.hasAttribute('verifies') ? '<win-scenario-verifies verifies="' + escape(attribute(element, 'verifies')) + '"></win-scenario-verifies>' : '') +
    '<win-scenario-steps steps="' + escape(attribute(element, 'steps')) + '"></win-scenario-steps>';
}));
