// A notification at the bottom right: its icon, its message, the command it gives to copy, and its close button
customElements.define('win-notification', component(function (element) {
  var command = attribute(element, 'command');
  element.innerHTML = icon('info') + '<div class="message"><p>' + escape(attribute(element, 'message')) + '</p>' +
    (command ? '<p class="command"><code>' + escape(command) + '</code><span class="btn">Copy</span></p>' : '') + '</div>' + icon('close');
}));
