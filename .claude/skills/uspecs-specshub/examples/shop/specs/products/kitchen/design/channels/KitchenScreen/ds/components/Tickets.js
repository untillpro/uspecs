// The tickets, `table | age | lines` each, separated by `;`
customElements.define('kit-tickets', class extends HTMLElement {
  connectedCallback() {
    this.innerHTML = rows(this.getAttribute('tickets')).map(function (cells) {
      return '<article><div class="table">Table ' + escape(cells[0]) + ' · ' + escape(cells[1]) + '</div><p>' + escape(cells[2]) + '</p></article>';
    }).join('');
  }
});
