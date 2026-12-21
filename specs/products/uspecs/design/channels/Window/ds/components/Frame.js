var SIDE = ['win-worksets', 'win-spec-search', 'win-spec-tree'];
var OVER = ['win-manage-menu', 'win-context-menu', 'win-notification', 'win-page-window', 'win-er-diagram', 'win-zoom-bubble'];

// The window: its header, the activity bar, the side bar, the editor, and the panel; what is inside it goes where its tag belongs
customElements.define('win-frame', component(function (element) {
  whenParsed(function () {
    var children = Array.prototype.slice.call(element.children);
    var panel = attribute(element, 'panel');
    function button(name, count) {
      return '<span class="hbtn' + (panel === name ? ' on' : '') + '">' + escape(name) + (count ? ' <span class="count">' + escape(count) + '</span>' : '') + '</span>';
    }
    element.innerHTML =
      '<div class="header"><span class="nav">' + icon('back') + '</span><span class="nav">' + icon('forward') + '</span><b>' + escape(attribute(element, 'hub')) + '</b>' +
      button('Open questions', attribute(element, 'questions')) + button('Format errors', attribute(element, 'problems', '0')) +
      button('Code issues', attribute(element, 'issues', '0')) + button('Output', '') +
      '<span class="stats">' + escape(attribute(element, 'stats')) + '</span></div>' +
      '<div class="body"><nav class="activity"><span class="view">' + icon('spec-hub') + '</span><span class="manage">' + icon('gear') + '</span></nav>' +
      '<aside class="side"></aside><div class="sash"></div><main class="editor"><div class="page"></div></main></div>';
    var side = element.querySelector('.side');
    var editor = element.querySelector('.editor');
    var page = element.querySelector('.page');
    children.forEach(function (child) {
      var tag = child.tagName.toLowerCase();
      if (SIDE.indexOf(tag) >= 0) {
        side.appendChild(child);
      } else if (tag === 'win-editor-tabs') {
        editor.insertBefore(child, page);
      } else if (tag === 'win-find-bar') {
        // Over the page, where it starts, as its top is left to it
        editor.insertBefore(child, page);
      } else if (tag === 'win-panel') {
        editor.appendChild(child);
      } else if (OVER.indexOf(tag) >= 0) {
        element.appendChild(child);
      } else {
        page.appendChild(child);
      }
    });
  });
}));
