// A section of a page, around what is in it: its head, a twisty, its heading in capitals, its count, and its action; the heading that
// what is in it draws is hidden. A click on the head, or Enter or Space on its twisty, folds it or unfolds it; `emphasis` marks the
// section that the page is about, under a thick rule, its heading larger; and the action of Paths, the icon Collapse extensions, its
// name in `action`, folds every extension in it, and is Expand extensions while they are all folded, which unfolds them
customElements.define('win-page-section', component(function (element) {
  var heading = attribute(element, 'heading');
  var action = attribute(element, 'action');
  var head = document.createElement('div');
  head.className = 'head';
  head.innerHTML = '<span class="tw" role="button" tabindex="0" aria-expanded="' + !element.hasAttribute('collapsed') + '" aria-label="Fold ' + escape(heading) + '">' +
    icon('twisty-open') + '</span><h2>' + escape(heading) + '</h2>' +
    (attribute(element, 'count') ? '<span class="count">' + escape(attribute(element, 'count')) + '</span>' : '') +
    (action ? '<span class="act" role="button" tabindex="0" title="' + escape(action) + '" aria-label="' + escape(action) + '">' + icon('collapse-all') + '</span>' : '');
  element.insertBefore(head, element.firstChild);
  function extensions() {
    return Array.prototype.slice.call(element.querySelectorAll('win-uc-path:not([main])'));
  }
  function folded() {
    var all = extensions();
    return all.length > 0 && all.every(function (path) { return path.hasAttribute('collapsed'); });
  }
  function act() {
    var all = !folded();
    extensions().forEach(function (path) { fold(path, all); });
  }
  element.addEventListener('click', function (event) {
    if (event.target.closest('.act') && event.target.closest('win-page-section') === element) {
      act();
    } else if (event.target.closest('.head') === head) {
      fold(element, !element.hasAttribute('collapsed'));
    }
    var button = head.querySelector('.act');
    if (button) {
      var expand = folded();
      var text = expand ? action.replace(/^Collapse/, 'Expand') : action;
      button.innerHTML = icon(expand ? 'expand-all' : 'collapse-all');
      button.setAttribute('title', text);
      button.setAttribute('aria-label', text);
    }
  });
  head.addEventListener('keydown', function (event) {
    if ((event.key === 'Enter' || event.key === ' ') && event.target.closest('.tw, .act')) {
      event.preventDefault();
      event.target.click();
    }
  });
}));
