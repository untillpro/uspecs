// The ER diagram of a model in a window of its own, over the frame: its title, named by `context`, its bar, the filter, its counts, Zoom
// out, Zoom in, and Fit, the diagram, and what its colours mean; `entities`, `links`, and `filter` as the shared helpers of the ER diagram
// read them; zoomed and moved as every diagram is
customElements.define('win-er-diagram', component(function (element) {
  var context = attribute(element, 'context');
  function tool(name, title) {
    return '<button type="button" class="tool" data-act="' + name + '" title="' + title + '" aria-label="' + title + '">' + icon(name) + '</button>';
  }
  element.innerHTML = '<div class="title"><span>' + escape(context) + ' · ER diagram · uspecsui</span>' + icon('minimize') + icon('maximize') + icon('close') + '</div>' +
    '<div class="bar">' + erFilter(element) + '<span class="tools">' + tool('minus', 'Zoom out (-)') + tool('plus', 'Zoom in (+)') + tool('fit', 'Fit (0)') + '</span></div>' +
    '<div class="view"></div>' +
    '<div class="foot"><span><i></i>' + escape(context) + '</span><span><i class="other"></i>another Context</span><span><i class="hit"></i>matches the filter</span></div>';
  var view = element.querySelector('.view');
  var zoomed = zoomable(view, function () {
    var svg = view.querySelector('svg');
    if (!svg || !view.clientWidth) {
      return null;
    }
    var width = Number(svg.getAttribute('width')), height = Number(svg.getAttribute('height'));
    var scale = Math.min(1.1, (view.clientWidth - 24) / width, (view.clientHeight - 24) / height);
    return { scale: scale, x: (view.clientWidth - width * scale) / 2, y: (view.clientHeight - height * scale) / 2 };
  });
  var fit = zoomed.fit;
  element.querySelector('.tools').addEventListener('click', function (event) {
    var pressed = event.target.closest('.tool');
    var act = pressed && pressed.getAttribute('data-act');
    if (act === 'fit') {
      fit();
    } else if (act) {
      zoomed.zoom(act === 'plus' ? 1.25 : 0.8);
    }
  });
  erShow(element, fit);
  // The frame that the window is over may be drawn after it, and the stage may show it later: fit once it has a size
  new ResizeObserver(fit).observe(view);
}));
