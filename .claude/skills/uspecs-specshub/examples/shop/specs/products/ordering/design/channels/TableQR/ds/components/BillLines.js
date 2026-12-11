customElements.define('tqr-bill-lines', class extends HTMLElement {
  connectedCallback() {
    var lines = rows(this.getAttribute('lines')).map(function (cells) {
      return '<li><span class="article">' + escape(cells[0]) + ' × ' + escape(cells[1]) + '</span><span class="paid">' + escape(cells[3]) + '</span><span>' + escape(cells[2]) + '</span></li>';
    });
    this.innerHTML = '<ul>' + lines.join('') + '</ul>'
      + '<div class="total"><span>Paid ' + escape(this.getAttribute('paid')) + ' of ' + escape(this.getAttribute('total')) + '</span><span>' + escape(this.getAttribute('outstanding')) + ' to pay</span></div>';
  }
});
