// An open question as a box: `qid`, e.g. `Q-4`, `severity`, high, medium, or low, `kind`, `owner`, `question`, `quotes`, a list, each
// `where: "words"`, `problem`, `readings`, a list, `…` last when more are possible, and `proposed`; with `decided`, a decision: `decided-by`,
// `decided-on`, `decision`, and `sources`, a list, `agent` as `decided-by` for one that an agent took from them; `focus` marks the one picked in the panel. In a text, `{Maxim}` is a link and a word in backticks code
customElements.define('win-open-question', component(function (element) {
  function text(value) {
    return escape(value).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\{([^}]+)\}/g, '<span class="ref">$1</span>');
  }
  var decided = element.hasAttribute('decided');
  var head = icon(decided ? 'info' : attribute(element, 'severity') === 'high' ? 'caution' : 'warning') + '<span class="qid">' + escape(attribute(element, 'qid')) + '</span>';
  if (decided) {
    head += '<span class="word">Decided</span>' + (attribute(element, 'decided-by') === 'agent' ? '<span class="agent">by agent</span>' : '<span>by ' + text(attribute(element, 'decided-by')) + '</span>') + '<span class="on">on ' + escape(attribute(element, 'decided-on')) + '</span>';
  } else {
    head += '<span class="word">' + escape(attribute(element, 'severity')) + '</span>' +
      (attribute(element, 'kind') ? '<span class="kind">' + escape(attribute(element, 'kind')) + '</span>' : '') +
      (attribute(element, 'owner') ? '<span>' + text(attribute(element, 'owner')) + '</span>' : '');
  }
  var html = '<div class="head">' + head + '</div><p class="question">' + text(attribute(element, 'question')) + '</p>';
  if (decided) {
    html += '<p class="decision">' + text(attribute(element, 'decision')) + '</p>';
    var sources = list(attribute(element, 'sources'));
    if (sources.length) {
      html += '<p class="sources"><span class="label">Derived from</span></p><ul>' + sources.map(function (source) {
        return '<li>' + text(source) + '</li>';
      }).join('') + '</ul>';
    }
  } else {
    html += list(attribute(element, 'quotes')).map(function (quote) {
      var at = quote.indexOf('"');
      var where = at > 0 ? quote.slice(0, at).replace(/[,:]\s*$/, '') : '';
      return '<blockquote>' + (where ? '<span class="where">' + text(where) + '</span>' : '') + text(at >= 0 ? quote.slice(at) : quote) + '</blockquote>';
    }).join('');
    var readings = list(attribute(element, 'readings'));
    if (attribute(element, 'problem')) {
      html += '<p class="problem">' + text(attribute(element, 'problem')) + '</p>';
    }
    if (readings.length) {
      html += '<ul class="readings">' + readings.map(function (reading) {
        return '<li' + (reading === '…' ? ' class="more"' : '') + '>' + text(reading) + '</li>';
      }).join('') + '</ul>';
    }
    if (attribute(element, 'proposed')) {
      html += '<p class="proposed"><span class="label">Proposed</span> ' + text(attribute(element, 'proposed')) + '</p>';
    }
  }
  element.innerHTML = html;
}));
