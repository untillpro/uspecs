// What the shared components draw with, which the design system also gives the scripts of the channels, which load after it: `ds.escape`
// and `ds.rows`
function escape(text) {
  return String(text || '').replace(/[&<>"]/g, function (c) {
    return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c];
  });
}

function rows(text) {
  return String(text || '').split(';').map(function (row) {
    return row.split('|').map(function (cell) { return cell.trim(); });
  }).filter(function (cells) { return cells[0]; });
}

window.ds = { escape: escape, rows: rows };
