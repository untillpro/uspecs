customElements.define('tqr-cart-lines', class extends HTMLElement {
  connectedCallback() {
    var lines = rows(this.getAttribute('lines')).map(function (cells) {
      return '<li><span class="article">' + escape(cells[0]) + '</span><span>× ' + escape(cells[1]) + '</span></li>';
    });
    this.innerHTML = '<ul>' + lines.join('') + '</ul><div class="total"><span>Total</span><span>' + escape(this.getAttribute('total')) + '</span></div>';
  }
});
