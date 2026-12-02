// The custom element of each component of the QR app, a classic script, which loads after the shared one and draws with its `ds.escape` and
// `ds.rows`; each draws itself from its attributes
(function () {
  var escape = ds.escape;
  var rows = ds.rows;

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

  customElements.define('tqr-article-tile', class extends HTMLElement {
    connectedCallback() {
      this.innerHTML = '<span class="name">' + escape(this.getAttribute('name')) + '</span><span class="price">' + escape(this.getAttribute('price')) + '</span><button type="button">Add</button>';
    }
  });

  customElements.define('tqr-cart-lines', class extends HTMLElement {
    connectedCallback() {
      var lines = rows(this.getAttribute('lines')).map(function (cells) {
        return '<li><span class="article">' + escape(cells[0]) + '</span><span>× ' + escape(cells[1]) + '</span></li>';
      });
      this.innerHTML = '<ul>' + lines.join('') + '</ul><div class="total"><span>Total</span><span>' + escape(this.getAttribute('total')) + '</span></div>';
    }
  });

  customElements.define('tqr-bill-lines', class extends HTMLElement {
    connectedCallback() {
      var lines = rows(this.getAttribute('lines')).map(function (cells) {
        return '<li><span class="article">' + escape(cells[0]) + ' × ' + escape(cells[1]) + '</span><span class="paid">' + escape(cells[3]) + '</span><span>' + escape(cells[2]) + '</span></li>';
      });
      this.innerHTML = '<ul>' + lines.join('') + '</ul>'
        + '<div class="total"><span>Paid ' + escape(this.getAttribute('paid')) + ' of ' + escape(this.getAttribute('total')) + '</span><span>' + escape(this.getAttribute('outstanding')) + ' to pay</span></div>';
    }
  });

  customElements.define('tqr-tip-chooser', class extends HTMLElement {
    connectedCallback() {
      var chosen = this.getAttribute('chosen');
      this.innerHTML = String(this.getAttribute('presets') || '').split(',').concat(['Custom']).map(function (preset) {
        var value = preset.trim();
        return '<button type="button" aria-pressed="' + (value === chosen) + '">' + escape(value) + '</button>';
      }).join('');
    }
  });
})();
