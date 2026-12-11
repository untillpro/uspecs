customElements.define('primary-button', class extends HTMLElement {
  connectedCallback() {
    this.innerHTML = '<button type="button">' + escape(this.getAttribute('label')) + '</button>';
  }
});
