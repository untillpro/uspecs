// The bar of the sections of a page, `name | count`, the one that `emphasis` names in bold; it stays over the page as the page scrolls, a
// click on a section goes to it, unfolded, and marks it, and the section in view is marked, the last whose top is under the bar; at its
// end, the icon Collapse all folds every section of the page to its head, and Expand all, while every one is folded, unfolds them all,
// what is inside them, such as the extensions of Paths, as it was
customElements.define('win-page-sections', component(function (element) {
  var emphasis = attribute(element, 'emphasis');
  var picked = null;
  element.innerHTML = rows(attribute(element, 'sections')).map(function (cells, index) {
    return '<a data-section="' + escape(cells[0]) + '"' + (cells[0] === emphasis ? ' class="emphasis"' : '') + (index === 0 ? ' aria-current="location"' : '') +
      ' title="Go to ' + escape(cells[0]) + '">' + escape(cells[0]) + (cells[1] ? ' <span class="count">' + escape(cells[1]) + '</span>' : '') + '</a>';
  }).join('') + '<span class="all" role="button" tabindex="0" title="Collapse all sections" aria-label="Collapse all sections">' + icon('collapse-all') + '</span>';
  var toggle = element.querySelector('.all');
  // The sections of the page, a group of the section Components among them, but not one drawn in a thumbnail of a card
  function sections() {
    return Array.prototype.slice.call(scroller(element).querySelectorAll('win-page-section')).filter(function (section) { return !section.closest('.stage'); });
  }
  function folded() {
    var all = sections();
    return all.length > 0 && all.every(function (section) { return section.hasAttribute('collapsed'); });
  }
  // The toggle shows what it does next, after any click on the page, as a click on the head of a section or on a pill changes it
  function label() {
    var expand = folded();
    var text = expand ? 'Expand all sections' : 'Collapse all sections';
    toggle.innerHTML = icon(expand ? 'expand-all' : 'collapse-all');
    toggle.setAttribute('title', text);
    toggle.setAttribute('aria-label', text);
  }
  toggle.addEventListener('click', function () {
    var shut = !folded();
    sections().forEach(function (section) { fold(section, shut); });
  });
  toggle.addEventListener('keydown', function (event) {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      toggle.click();
    }
  });
  document.addEventListener('click', label);
  function mark() {
    var page = scroller(element);
    var shown = picked;
    if (!shown) {
      var limit = under(page) + 24;
      sections().forEach(function (section) {
        if (within(page, section) <= limit) {
          shown = section;
        }
      });
    }
    element.querySelectorAll('a').forEach(function (link, index) {
      var on = shown ? link.getAttribute('data-section') === shown.getAttribute('heading') : index === 0;
      if (on) {
        link.setAttribute('aria-current', 'location');
      } else {
        link.removeAttribute('aria-current');
      }
    });
  }
  element.addEventListener('click', function (event) {
    var link = event.target.closest('a[data-section]');
    var target = null;
    sections().forEach(function (section) {
      if (link && section.getAttribute('heading') === link.getAttribute('data-section')) {
        target = section;
      }
    });
    if (target) {
      fold(target, false);
      picked = target;
      go(element, target);
      mark();
    }
  });
  // The section picked stays marked while the page scrolls to it, until the analyst scrolls or clicks
  ['wheel', 'keydown', 'mousedown', 'touchstart'].forEach(function (name) {
    document.addEventListener(name, function () {
      picked = null;
    }, true);
  });
  document.addEventListener('scroll', function (event) {
    if (event.target === scroller(element) || (event.target === document && scroller(element) === document.scrollingElement)) {
      mark();
    }
  }, true);
}));
