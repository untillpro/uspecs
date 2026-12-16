// An item that states a contradiction with a source: not equal, its tooltip the sources, `of`, e.g. `PRD R-QR-9`
customElements.define('win-contradicts-sign', component(function (element) {
  var tip = 'contradicts ' + (attribute(element, 'of') || 'a source');
  element.setAttribute('role', 'img');
  element.setAttribute('title', tip);
  element.setAttribute('aria-label', tip);
  element.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 6h10M3 10h10M11 2.8 5 13.2"/></svg>';
}));
