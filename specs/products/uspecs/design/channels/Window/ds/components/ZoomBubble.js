// The zoom of the window at its top right, `zoom` in percent: its value, Zoom out, Zoom in, by the steps of a browser, and Reset. In a frame
// it zooms what the frame shows, and the wheel with Ctrl over the frame does too, but over a diagram. Drawn, it stays, not for a moment
customElements.define('win-zoom-bubble', component(function (element) {
  var STEPS = [50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300];
  var zoom = Number(attribute(element, 'zoom', '100'));
  element.innerHTML = '<span class="n"></span>' +
    '<span class="btn minus" role="button" title="Zoom out (Ctrl+-)">' + icon('minus') + '</span>' +
    '<span class="btn plus" role="button" title="Zoom in (Ctrl++)">' + icon('plus') + '</span>' +
    '<span class="reset" role="button" title="Back to 100% (Ctrl+0)">Reset</span>';
  function show() {
    element.querySelector('.n').textContent = zoom + '%';
    var frame = element.closest('win-frame');
    if (!frame) return;
    frame.style.gridTemplateRows = 'calc(var(--titlebar-h) * ' + zoom / 100 + ') minmax(0, 1fr)';
    frame.querySelectorAll(':scope > .header, :scope > .body').forEach(function (part) { part.style.zoom = zoom / 100; });
    element.style.zoom = zoom / 100;
  }
  function step(by) {
    var next = by > 0 ? STEPS.filter(function (one) { return one > zoom; })[0] : STEPS.filter(function (one) { return one < zoom; }).pop();
    zoom = by ? next || zoom : 100;
    show();
  }
  element.querySelector('.minus').addEventListener('click', function () { step(-1); });
  element.querySelector('.plus').addEventListener('click', function () { step(1); });
  element.querySelector('.reset').addEventListener('click', function () { step(0); });
  // Once the frame is drawn
  whenParsed(function () {
    setTimeout(function () {
      show();
      var frame = element.closest('win-frame');
      if (frame) {
        frame.addEventListener('wheel', function (event) {
          if ((!event.ctrlKey && !event.metaKey) || event.target.closest('win-diagram, win-er-preview > .view, win-er-diagram, win-drawing')) return;
          event.preventDefault();
          step(event.deltaY < 0 ? 1 : -1);
        }, { passive: false });
      }
    }, 50);
  });
}));
