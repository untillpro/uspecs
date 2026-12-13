// A diagram of Mermaid, an example flow of three parts drawn as Mermaid draws it, with its tools on a hover, Expand and Copy; with
// `expanded`, open over the frame, fit to it, its bar of Zoom out, Zoom in, Fit, Copy, and its close. Expand opens it, and its close,
// Escape, or a click outside closes it; the wheel zooms it at the pointer, and a drag moves it
var diagrams = 0;
ICONS.expand = '<path d="M9.5 2.5h4v4M13.5 2.5 9 7M6.5 13.5h-4v-4M2.5 13.5 7 9"/>';
ICONS.copy = '<rect x="5.5" y="5.5" width="8" height="8" rx="1"/><path d="M10.5 5.5V3.5a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2"/>';
ICONS.minus = '<path d="M3 8h10"/>';
ICONS.fit = '<path d="M2.5 6V3.5a1 1 0 0 1 1-1H6M10 2.5h2.5a1 1 0 0 1 1 1V6M13.5 10v2.5a1 1 0 0 1-1 1H10M6 13.5H3.5a1 1 0 0 1-1-1V10"/>';

customElements.define('win-diagram', component(function (element) {
  var arrow = 'win-diagram-arrow-' + (++diagrams);
  var flow = '<svg class="flow" viewBox="0 0 320 220" width="320" height="220" aria-label="An example flow">' +
    '<defs><marker id="' + arrow + '" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">' +
    '<path d="M0 0 10 5 0 10Z" class="head"/></marker></defs>' +
    '<rect class="node" x="120" y="10" width="80" height="36"/><text x="160" y="33">Window</text>' +
    '<rect class="node" x="20" y="164" width="80" height="36"/><text x="60" y="187">Hub</text>' +
    '<rect class="node" x="220" y="164" width="80" height="36"/><text x="260" y="187">Menus</text>' +
    '<path class="edge" d="M140 46C110 90 70 120 62 162" marker-end="url(#' + arrow + ')"/>' +
    '<path class="edge" d="M180 46C210 90 250 120 258 162" marker-end="url(#' + arrow + ')"/>' +
    '<rect class="label" x="38" y="92" width="76" height="16"/><text class="small" x="76" y="104">the folder</text>' +
    '<rect class="label" x="206" y="92" width="76" height="16"/><text class="small" x="244" y="104">ContextMenu</text>' +
    '</svg>';
  function tool(name, title) {
    return '<button type="button" class="tool" data-act="' + name + '" title="' + title + '" aria-label="' + title + '">' + icon(name) + '</button>';
  }
  element.innerHTML = '<div class="drawn">' + flow + '<div class="tools">' + tool('expand', 'Expand') + tool('copy', 'Copy the source') + '</div></div>' +
    '<div class="overlay" hidden><div class="panel" role="dialog" aria-label="Diagram"><div class="bar">' +
    tool('minus', 'Zoom out (-)') + tool('plus', 'Zoom in (+)') + tool('fit', 'Fit (0)') + tool('copy', 'Copy the source') + tool('close', 'Close (Escape)') +
    '</div><div class="view">' + flow + '</div></div></div>';
  var overlay = element.querySelector('.overlay');
  var view = element.querySelector('.view');
  var svg = view.querySelector('svg');
  var scale = 1, x = 0, y = 0, from = null;
  function place() { svg.style.transform = 'translate(' + x + 'px, ' + y + 'px) scale(' + scale + ')'; }
  function fit() {
    var room = view.getBoundingClientRect();
    scale = Math.min((room.width - 48) / 320, (room.height - 48) / 220, 4);
    x = (room.width - 320 * scale) / 2;
    y = (room.height - 220 * scale) / 2;
    place();
  }
  function zoom(by, cx, cy) {
    var room = view.getBoundingClientRect();
    if (cx === undefined) { cx = room.width / 2; cy = room.height / 2; }
    var next = Math.min(Math.max(scale * by, 0.1), 10);
    x = cx - (cx - x) * next / scale;
    y = cy - (cy - y) * next / scale;
    scale = next;
    place();
  }
  // Over the frame that it is in, its box, as the app covers its own window; over the page with none
  function open() {
    var frame = element.closest('win-frame');
    overlay.hidden = false;
    if (frame) {
      // In the units of the box that holds the overlay, which a page that scales the frame scales too
      overlay.style.inset = 'auto';
      overlay.style.top = '0px';
      overlay.style.left = '0px';
      overlay.style.width = frame.offsetWidth + 'px';
      overlay.style.height = frame.offsetHeight + 'px';
      var origin = overlay.getBoundingClientRect();
      var scaled = origin.width / overlay.offsetWidth || 1;
      var box = frame.getBoundingClientRect();
      overlay.style.top = (box.top - origin.top) / scaled + 'px';
      overlay.style.left = (box.left - origin.left) / scaled + 'px';
    }
    fit();
  }
  function close() { overlay.hidden = true; }
  function act(event) {
    var it = event.target.closest('.tool');
    if (event.target === overlay) close();
    if (!it) return;
    var act = it.getAttribute('data-act');
    if (act === 'expand') open();
    if (act === 'close') close();
    if (act === 'fit') fit();
    if (act === 'plus') zoom(1.25);
    if (act === 'minus') zoom(1 / 1.25);
    if (act === 'copy') {
      it.innerHTML = icon('check');
      setTimeout(function () { it.innerHTML = icon('copy'); }, 1500);
    }
  }
  element.addEventListener('click', act);
  view.addEventListener('wheel', function (event) {
    event.preventDefault();
    var room = view.getBoundingClientRect();
    zoom(Math.exp(-event.deltaY * 0.0015), event.clientX - room.left, event.clientY - room.top);
  }, { passive: false });
  view.addEventListener('pointerdown', function (event) {
    from = { px: event.clientX, py: event.clientY, x: x, y: y };
    view.setPointerCapture(event.pointerId);
  });
  view.addEventListener('pointermove', function (event) {
    if (!from) return;
    x = from.x + event.clientX - from.px;
    y = from.y + event.clientY - from.py;
    place();
  });
  view.addEventListener('pointerup', function () { from = null; });
  document.addEventListener('keydown', function (event) {
    if (overlay.hidden) return;
    if (event.key === 'Escape') close();
    if (event.key === '+' || event.key === '=') zoom(1.25);
    if (event.key === '-') zoom(1 / 1.25);
    if (event.key === '0') fit();
  });
  if (element.hasAttribute('expanded')) whenParsed(function () { setTimeout(open, 50); });
}));
