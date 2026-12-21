// The body of an item, after its fields, under no heading: its blocks, each `kind | …`, a paragraph `p | text`, a list `ul | entry | entry` or
// `ol | entry | entry`, a table `table | head / head | cell / cell`, its first row its header, a fenced block of code `code | info | line | line`,
// a quote `quote | text`, an open question `question | qid | severity | kind | owner | question | quotes | problem | readings | proposed`,
// and a decision `decision | qid | decided-by | decided-on | question | decision`, each a box of its own; in a text, `{UC-4}` is a link, a
// word in backticks code, and `// TODO(Maxim):`, of a specification of before 0.35, the mark of an open question, and `Proposed:` after it the
// mark of its proposed answer; an inline link, `[text](target)`, is a term when its target is in the glossary, a
// page outside when it is a URL, with its icon, and else a link to a page of the specification, each with its target as its tooltip
customElements.define('win-item-body', component(function (element) {
  function link(match, label, target) {
    if (/^https?:/.test(target)) {
      return '<span class="link web" title="' + target + '">' + label + icon('popout') + '</span>';
    }
    return '<span class="' + (/glossary\.md#/.test(target) ? 'term' : 'link') + '" title="' + target + '">' + label + '</span>';
  }
  function text(value) {
    var at = value.indexOf('// TODO');
    var html = escape(at < 0 ? value : value.slice(0, at)).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\[([^\]]*)\]\(([^)\s]+)\)/g, link)
      .replace(/\{([^}]+)\}/g, '<span class="ref">$1</span>');
    if (at < 0) {
      return html;
    }
    var mark = /^(\/\/ TODO(?:\([^)]*\))?:?)\s*([\s\S]*?)(?:\s*(Proposed:)\s*([\s\S]*))?$/.exec(value.slice(at));
    return html + '<span class="todo">' + escape(mark[1]) + '</span> ' + text(mark[2]) + (mark[3] ? ' <span class="todo">' + mark[3] + '</span> ' + text(mark[4]) : '');
  }
  element.innerHTML = rows(attribute(element, 'blocks')).map(function (cells) {
    var kind = cells[0], rest = cells.slice(1);
    if (kind === 'ul' || kind === 'ol') {
      return '<' + kind + '>' + rest.map(function (entry) { return '<li>' + text(entry) + '</li>'; }).join('') + '</' + kind + '>';
    }
    if (kind === 'table') {
      var lines = rest.map(function (row) { return row.split('/').map(function (cell) { return cell.trim(); }); });
      return '<table>' + lines.map(function (row, index) {
        var tag = index === 0 ? 'th' : 'td';
        return '<tr>' + row.map(function (cell) { return '<' + tag + '>' + text(cell) + '</' + tag + '>'; }).join('') + '</tr>';
      }).join('') + '</table>';
    }
    if (kind === 'code') {
      return '<pre>' + escape(rest.slice(1).join('\n')) + '</pre>';
    }
    if (kind === 'question') {
      return openQuestion(rest);
    }
    if (kind === 'decision') {
      return openDecision(rest);
    }
    if (kind === 'quote') {
      return '<blockquote>' + text(rest.join(' | ')) + '</blockquote>';
    }
    return '<p>' + text(rest.join(' | ')) + '</p>';
  }).join('');
}));
