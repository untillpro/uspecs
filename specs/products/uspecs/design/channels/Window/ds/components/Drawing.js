// The drawing of an interaction context or a component: its named drawings or its places after the heading, the switches of the
// themes and the layouts, the zoom, the button of its anatomy, and with `map` the one of the navigation map; in a section, which draws the
// heading, these in a bar over the drawing; then the screen of the product in its frame, here a stand-in, and what it is drawn from
customElements.define('win-drawing', component(function (element) {
  var drawings = list(attribute(element, 'drawings'));
  var themes = list(attribute(element, 'themes'));
  var layouts = list(attribute(element, 'layouts'));
  var tools = (drawings.length > 1 ? segment(drawings, attribute(element, 'drawing', drawings[0])) : '') + '<span class="switches">' +
    (themes.length > 1 ? '<span class="switch">Theme' + segment(themes, attribute(element, 'theme', themes[0])) + '</span>' : '') +
    (layouts.length > 1 ? '<span class="switch">Layout' + segment(layouts, attribute(element, 'layout', layouts[0])) + '</span>' : '') +
    '<span class="switch">Zoom' + '<span class="seg"><span title="Zoom out">' + icon('minus') + '</span><span title="Its real size">' + escape(attribute(element, 'zoom', '100')) + '%</span><span title="Zoom in">' + icon('plus') + '</span><span class="on" title="Fit">' + icon('fit') + '</span></span>' + '</span>' +
    '<span class="btn">' + icon('popout') + 'Anatomy</span>' + (element.hasAttribute('map') ? '<span class="btn">' + icon('popout') + 'Navigation map</span>' : '') + '</span>';
  element.innerHTML = (element.closest('win-page-section') ? '<div class="bar">' + tools + '</div>' : '<h2>Drawing' + tools + '</h2>') +
    '<div class="frame"><div class="screen"><div class="nav"></div><div class="list"><i></i><i></i><i></i><i></i></div><div class="tiles"><i></i><i></i><i></i><i></i><i></i><i></i></div></div></div>' +
    '<p class="from">Drawn from ' + escape(attribute(element, 'from')) + '</p>';
}));
