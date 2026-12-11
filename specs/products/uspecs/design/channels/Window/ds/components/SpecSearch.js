// The search of the tree: by Names or by Contents, and its box, with the `count` of what it found at its end
customElements.define('win-spec-search', component(function (element) {
  var mode = attribute(element, 'mode', 'Names');
  var text = attribute(element, 'text');
  var count = attribute(element, 'count');
  // `busy`: a search runs, or the files are listed, a short bar moving along the bottom edge of the box
  var busy = element.hasAttribute('busy') ? '<span class="busy"><span></span></span>' : '';
  element.innerHTML = segment(['Names', 'Contents'], mode) + '<span class="box' + (text ? ' on' : '') + '">' + icon('filter') + busy +
    (text ? '<span>' + escape(text) + '</span>' : '<span class="hint">' + (mode === 'Names' ? 'Find items, rules, and files by name' : 'Search the text of the items and the files') + '</span>') +
    (text && count ? '<span class="found">' + escape(count) + '</span>' : '') + '</span>';
  var stroke = element.querySelector('.busy span');
  if (stroke && stroke.animate) {
    stroke.animate([{ left: '-30%' }, { left: '100%' }], { duration: 1000, easing: 'ease-in-out', iterations: Infinity });
  }
}));
