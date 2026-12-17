// The menu of a right click: its `items`, separated by `;`, over the panel
customElements.define('win-context-menu', component(function (element) {
  element.innerHTML = attribute(element, 'items').split(';').map(function (item) {
    return '<div class="item">' + escape(item.trim()) + '</div>';
  }).join('');
}));
