// A page of a product that the checker writes, in a window of its own beside the main one: its title, and the page, here a stand-in
// of an anatomy, its switches, its drawing, and the tip of a part pinned
customElements.define('win-page-window', component(function (element) {
  element.innerHTML = '<div class="title"><span>' + escape(attribute(element, 'caption')) + '</span>' + icon('minimize') + icon('maximize') + icon('close') + '</div>' +
    '<div class="page"><p class="crumb">' + escape(attribute(element, 'channel')) + ' · interaction context</p><p class="switches">' +
    list(attribute(element, 'switches')).map(function (name, index) { return '<span' + (index === 0 ? ' class="on"' : '') + '>' + escape(name) + '</span>'; }).join('') +
    '</p><h3>' + escape(attribute(element, 'heading')) + '</h3><div class="screen"><i></i><i></i><i class="pinned"></i><i></i></div>' +
    '<div class="tip"><b>' + escape(attribute(element, 'part')) + '</b><span>' + escape(attribute(element, 'tip')) + '</span></div></div>';
}));
