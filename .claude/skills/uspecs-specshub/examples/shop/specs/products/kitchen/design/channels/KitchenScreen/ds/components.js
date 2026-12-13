// Written by `uspecs.py fix` from the parts in `components/`, `_shared` first, then each component by its name; edit the parts, never this file
(function () {
// --- components/_shared.js
// What the components of the kitchen screen draw with: `ds.escape` and `ds.rows` of the shared design system, whose script loads first
var escape = ds.escape;
var rows = ds.rows;

// --- components/Frame.js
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

// --- components/Tickets.js
// The tickets, `table | age | lines` each, separated by `;`
customElements.define('kit-tickets', class extends HTMLElement {
  connectedCallback() {
    this.innerHTML = rows(this.getAttribute('tickets')).map(function (cells) {
      return '<article><div class="table">Table ' + escape(cells[0]) + ' · ' + escape(cells[1]) + '</div><p>' + escape(cells[2]) + '</p></article>';
    }).join('');
  }
});
})();
