// What a Scenario verifies, `verifies`, its tags but its ID, its status, and its flag: `kind | ID | name`, a chip each, its name its
// tooltip; with no kind, a tag that names no item
customElements.define('win-scenario-verifies', component(function (element) {
  element.innerHTML = '<div class="tags"><span>Verifies</span>' + rows(attribute(element, 'verifies')).map(function (cells) {
    return cells[0] ? '<span title="' + escape(cells[2]) + '">' + rich('[' + cells[0] + '] ' + cells[1]) + '</span>' :
      '<span class="unlinked" title="names no item of the product">' + escape(cells[1]) + '</span>';
  }).join('') + '</div>';
}));
