// The preview of the ER diagram of a model on its page: the filter, its counts, its zoom, and the button Open in a window, over the diagram,
// whole, or what the filter keeps. Its attributes are those of `win-er-diagram`, which draws it, its filter, and its counts. The button
// shows the window of the diagram in the frame, if it has one, with the filter of the preview
customElements.define('win-er-preview', component(function (element) {
  function tool(name, title) {
    return '<button type="button" class="tool" data-act="' + name + '" title="' + title + '" aria-label="' + title + '">' + icon(name) + '</button>';
  }
  element.innerHTML = '<div class="bar">' + erFilter(element) + '<span class="tools">' + tool('minus', 'Zoom out') + tool('plus', 'Zoom in') + tool('fit', 'Fit') + '</span><button type="button" class="open" title="Open the diagram in its window, with the same filter">' + icon('popout') + 'Open in a window</button></div>' +
    '<div class="view"></div>';
  // As high as the whole diagram, so that the page stays still while the filter narrows it
  var whole = /height="([\d.]+)"/.exec(erSvg(erNarrowed(erGraph(element), '')));
  element.querySelector('.view').style.setProperty('--whole', Math.min(420, whole ? Number(whole[1]) : 0) + 'px');
  // Fit is where the style puts the diagram
  var zoomed = zoomable(element.querySelector('.view'), function () { return { scale: 1, x: 0, y: 0 }; }, true);
  erShow(element, zoomed.fit);
  element.addEventListener('click', function (event) {
    var pressed = event.target.closest('.tool');
    var act = pressed && pressed.getAttribute('data-act');
    if (act === 'fit') {
      zoomed.fit();
    } else if (act) {
      zoomed.zoom(act === 'plus' ? 1.25 : 0.8);
    }
    if (!event.target.closest('.open')) {
      return;
    }
    var frame = element.closest('win-frame');
    var floating = frame && frame.querySelector('win-er-diagram');
    if (floating) {
      floating.hidden = false;
      var input = floating.querySelector('input');
      input.value = element.querySelector('input').value;
      input.dispatchEvent(new Event('input'));
    }
  });
}));
