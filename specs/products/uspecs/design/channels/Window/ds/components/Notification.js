// A notification at the bottom right: its icon, of its tone, its message, the step under way with a moving bar, the last lines of what
// failed, the command it gives to copy, its buttons, the last one the primary, and its close button
customElements.define('win-notification', component(function (element) {
  var tone = attribute(element, 'tone', 'info');
  var command = attribute(element, 'command');
  var output = list(attribute(element, 'output'));
  var actions = list(attribute(element, 'actions'));
  element.className = tone;
  element.innerHTML = icon({ warning: 'warning', success: 'check' }[tone] || 'info') + '<div class="message"><p>' + escape(attribute(element, 'message')) + '</p>' +
    (element.hasAttribute('busy') ? '<div class="busy"></div>' : '') +
    (output.length ? '<div class="output">' + output.map(escape).join('<br>') + '</div>' : '') +
    (command ? '<p class="command"><code>' + escape(command) + '</code><span class="btn">Copy</span></p>' : '') +
    (actions.length ? '<p class="actions">' + actions.map(function (name, at) {
      return '<span class="btn' + (at === actions.length - 1 ? '' : ' secondary') + '">' + escape(name) + '</span>';
    }).join('') + '</p>' : '') + '</div>' + icon('close');
}));
