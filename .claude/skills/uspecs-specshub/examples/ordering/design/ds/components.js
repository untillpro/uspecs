// The custom element of each shared component, a classic script, so that a page opened from a file loads it; each draws itself from its
// attributes. It gives the scripts of the channels, which load after it, what they draw with: `ds.escape` and `ds.rows`
(function () {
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

  customElements.define('primary-button', class extends HTMLElement {
    connectedCallback() {
      this.innerHTML = '<button type="button">' + escape(this.getAttribute('label')) + '</button>';
    }
  });
})();
