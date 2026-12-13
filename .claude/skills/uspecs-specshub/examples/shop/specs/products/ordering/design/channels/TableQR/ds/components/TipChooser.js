customElements.define('tqr-tip-chooser', class extends HTMLElement {
  connectedCallback() {
    var chosen = this.getAttribute('chosen');
    this.innerHTML = String(this.getAttribute('presets') || '').split(',').concat(['Custom']).map(function (preset) {
      var value = preset.trim();
      return '<button type="button" aria-pressed="' + (value === chosen) + '">' + escape(value) + '</button>';
    }).join('');
  }
});
