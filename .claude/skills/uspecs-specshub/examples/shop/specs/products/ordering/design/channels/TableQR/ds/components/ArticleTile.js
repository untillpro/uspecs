customElements.define('tqr-article-tile', class extends HTMLElement {
  connectedCallback() {
    this.innerHTML = '<span class="name">' + escape(this.getAttribute('name')) + '</span><span class="price">' + escape(this.getAttribute('price')) + '</span><button type="button">Add</button>';
  }
});
