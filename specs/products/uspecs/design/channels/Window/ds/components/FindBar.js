// Find in the page, at the top right of the editor, over the page: its box, with the text of `text`, what it found, `3 of 12` or `No
// results`, the one before and the next, and its close; every match on the page marked, case aside and literal, by the CSS Custom
// Highlight API, the current one stronger, `current` of them, the first by default. As one types, it finds again; Enter or the next
// goes to the next, Shift+Enter or the one before to the one before, and Escape or its close closes it and its marks
customElements.define('win-find-bar', component(function (element) {
  element.innerHTML = '<input type="text" spellcheck="false" autocomplete="off" placeholder="Find" aria-label="Find in the page">' +
    '<span class="n"></span><span class="btn prev" role="button" title="Previous match (Shift+Enter)">' + icon('up') + '</span>' +
    '<span class="btn next" role="button" title="Next match (Enter)">' + icon('down') + '</span>' +
    '<span class="btn close" role="button" title="Close (Escape)">' + icon('close') + '</span>';
  var input = element.querySelector('input');
  var count = element.querySelector('.n');
  var ranges = [], current = 0;
  var supported = typeof Highlight !== 'undefined' && window.CSS && CSS.highlights;
  input.value = attribute(element, 'text');
  function find() {
    var frame = element.closest('win-frame');
    var page = frame && frame.querySelector('.page');
    var needle = input.value.toLowerCase();
    ranges = [];
    if (page && needle) {
      var walker = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
      var nodes = [], starts = [], whole = '';
      for (var node = walker.nextNode(); node; node = walker.nextNode()) {
        if (node.parentElement && node.parentElement.closest('svg, input')) continue;
        nodes.push(node);
        starts.push(whole.length);
        whole += node.data;
      }
      var lower = whole.toLowerCase();
      var locate = function (offset) {
        var at = 0;
        while (at + 1 < starts.length && starts[at + 1] <= offset) at++;
        return at;
      };
      for (var at = lower.indexOf(needle); at >= 0 && ranges.length < 2000; at = lower.indexOf(needle, at + needle.length)) {
        var a = locate(at), b = locate(at + needle.length - 1);
        var range = document.createRange();
        range.setStart(nodes[a], at - starts[a]);
        range.setEnd(nodes[b], at + needle.length - starts[b]);
        ranges.push(range);
      }
    }
    current = Math.min(current, Math.max(0, ranges.length - 1));
    paint();
  }
  function paint() {
    if (supported) {
      CSS.highlights.set('win-find', new Highlight(...ranges));
      if (ranges.length) CSS.highlights.set('win-find-current', new Highlight(ranges[current]));
      else CSS.highlights.delete('win-find-current');
    }
    count.textContent = !input.value ? '' : ranges.length ? (current + 1) + ' of ' + ranges.length : 'No results';
    element.classList.toggle('none', !!input.value && !ranges.length);
  }
  function step(by) {
    if (!ranges.length) return;
    current = (current + by + ranges.length) % ranges.length;
    paint();
    var target = ranges[current].startContainer.parentElement;
    if (target) target.scrollIntoView({ block: 'center' });
  }
  function close() {
    element.hidden = true;
    if (supported) { CSS.highlights.delete('win-find'); CSS.highlights.delete('win-find-current'); }
  }
  input.addEventListener('input', function () { current = 0; find(); });
  input.addEventListener('keydown', function (event) {
    if (event.key === 'Enter') { event.preventDefault(); step(event.shiftKey ? -1 : 1); }
    if (event.key === 'Escape') close();
  });
  element.querySelector('.prev').addEventListener('click', function () { step(-1); });
  element.querySelector('.next').addEventListener('click', function () { step(1); });
  element.querySelector('.close').addEventListener('click', close);
  // Once the page of the frame is drawn
  whenParsed(function () {
    setTimeout(function () {
      current = Math.max(0, (Number(attribute(element, 'current')) || 1) - 1);
      find();
    }, 50);
  });
}));
