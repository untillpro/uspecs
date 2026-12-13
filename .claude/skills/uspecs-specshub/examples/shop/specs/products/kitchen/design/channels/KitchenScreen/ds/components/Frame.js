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
