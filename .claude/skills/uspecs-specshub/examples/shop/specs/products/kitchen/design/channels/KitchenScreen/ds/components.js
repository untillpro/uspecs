// The custom element of each component of the kitchen screen, a classic script, which loads after the shared one and draws with its
// `ds.escape` and `ds.rows`; each draws itself from its attributes
(function () {
  var escape = ds.escape;
  var rows = ds.rows;

  // The frame of the kitchen screen: the clock at the top, then the content
  customElements.define('kit-frame', class extends HTMLElement {
    connectedCallback() {
      if (this.dataset.drawn) {
        return;
      }
      this.dataset.drawn = 'true';
      this.insertAdjacentHTML('afterbegin', '<header>' + escape(this.getAttribute('time')) + '</header>');
    }
  });

  // The tickets, `table | age | lines` each, separated by `;`
  customElements.define('kit-tickets', class extends HTMLElement {
    connectedCallback() {
      this.innerHTML = rows(this.getAttribute('tickets')).map(function (cells) {
        return '<article><div class="table">Table ' + escape(cells[0]) + ' · ' + escape(cells[1]) + '</div><p>' + escape(cells[2]) + '</p></article>';
      }).join('');
    }
  });
})();
