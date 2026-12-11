// A file of a project on its page, read-only: `size`, `warning`, the text of a warning over it, such as that the file is too large and
// only its first megabyte shows, or that it is not text, and `text`, its lines, each `\n`, numbered from `first`, 1 unless given, in a gutter, in mono, as written
customElements.define('win-file-view', component(function (element) {
  var warning = attribute(element, 'warning');
  var lines = attribute(element, 'text').split('\\n');
  var first = Number(attribute(element, 'first', '1')) || 1;
  element.innerHTML = (warning ? '<p class="warning">' + icon('warning') + '<span>' + escape(warning) + '</span></p>' : '') +
    '<div class="lines"><pre class="gutter">' + lines.map(function (line, index) { return String(index + first); }).join('\n') + '</pre><pre class="text">' +
    escape(lines.join('\n')) + '</pre></div>';
}));
