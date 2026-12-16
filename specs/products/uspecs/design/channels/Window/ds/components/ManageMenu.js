// The Manage menu of the gear, with its submenu Themes open when `open` names it
customElements.define('win-manage-menu', component(function (element) {
  function choices(title, names, on) {
    return '<div class="group">' + escape(title) + '</div>' + names.map(function (name) {
      return '<div class="item">' + (name === on ? icon('check') : '<span class="gap"></span>') + escape(name) + '</div>';
    }).join('');
  }
  var open = attribute(element, 'open') === 'Themes';
  element.innerHTML = '<div class="menu"><div class="item">Output</div><div class="item">Open Log Folder</div><div class="sep"></div><div class="item' + (open ? ' on' : '') +
    '">Themes' + icon('twisty') + '</div><div class="sep"></div><div class="item">Check for Updates</div></div>' +
    (open ? '<div class="menu sub">' + choices('Look', ['Warm', 'Code editor'], attribute(element, 'look', 'Warm')) +
      choices('Appearance', ['System', 'Light', 'Dark'], attribute(element, 'appearance', 'System')) +
      choices('Folder icons', ['Muted', 'By realm'], attribute(element, 'icons', 'Muted')) + '</div>' : '');
}));
