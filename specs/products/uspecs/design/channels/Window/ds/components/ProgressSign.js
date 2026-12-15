// How far a goal, a use case, a Scenario, or a path is implemented, `state`, verified, implemented, partly, or open, its word, or `tip`, its
// tooltip; `none`, for what has no Scenarios, draws nothing
customElements.define('win-progress-sign', component(function (element) {
  var WORD = { verified: 'verified', implemented: 'implemented', partly: 'partly implemented', open: 'not implemented' };
  var ring = '<circle cx="8" cy="8" r="6.4"/>';
  var DRAW = {
    verified: '<circle class="fill" cx="8" cy="8" r="6.4"/><path class="on" d="M5.2 8.3l2 2 3.6-4.3"/>',
    implemented: ring + '<path d="M5.2 8.3l2 2 3.6-4.3"/>',
    partly: ring + '<path class="fill" d="M8 1.6a6.4 6.4 0 0 0 0 12.8Z"/>',
    open: ring
  };
  var state = attribute(element, 'state');
  if (!DRAW[state]) {
    return;
  }
  var tip = attribute(element, 'tip') || WORD[state];
  element.setAttribute('role', 'img');
  element.setAttribute('title', tip);
  element.setAttribute('aria-label', tip);
  element.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true">' + DRAW[state] + '</svg>';
}));
