// The frame of the QR app: the venue and the table at the top, and the button of the bill at the bottom, after the content, once it is parsed
customElements.define('tqr-frame', class extends HTMLElement {
  connectedCallback() {
    if (this.dataset.drawn) {
      return;
    }
    this.dataset.drawn = 'true';
    this.insertAdjacentHTML('afterbegin', '<header><span>' + escape(this.getAttribute('venue')) + '</span><span>Table ' + escape(this.getAttribute('table')) + '</span></header>');
    var frame = this;
    function footer() {
      frame.insertAdjacentHTML('beforeend', '<footer><button type="button">The bill</button></footer>');
    }
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', footer);
    } else {
      footer();
    }
  }
});
