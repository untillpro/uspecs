// The steps of a Scenario, `steps`, as its file writes them, the keyword in bold
customElements.define('win-scenario-steps', component(function (element) {
  element.innerHTML = '<ol>' + list(attribute(element, 'steps')).map(function (step) {
    return '<li>' + escape(step).replace(/^(Given|When|Then|And|But) /, '<b>$1</b> ') + '</li>';
  }).join('') + '</ol>';
}));
