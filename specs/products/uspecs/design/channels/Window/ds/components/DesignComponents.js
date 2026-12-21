// The components of a design system, the section Components of its page: a search box, live, which starts with the text of `search`,
// and a card per component, `cards`, a row each, `name | title | tag | clause | when | used | thumb`: `when` when to choose it, shown
// after the label When, none when empty, `used` how many interaction contexts
// place it directly, `used by 4`, `inside other components`, or empty, no line; `thumb` `drawn`, its thumbnail the next child of the element, the component as an
// interaction context places it, with `drawn 720` the width in pixels that its place gives it, `window`, a component that draws only in a
// window of its own, `none`, one that nothing places, or `empty`, a box left empty, as the card of this component
// has, which draws no thumbnail of itself. A thumbnail is shrunk to fit its box, and centred, but never below half its size:
// a wider one shows its left part, cut at the edge of the box. The search narrows the cards to those whose name, title, tag, clause,
// which stands for the description here, or `when` holds its text, case aside, and marks it; the count of the section that holds it then reads
// `3 of 40`. A click on a card opens the page of its component, which the app does; the drawing only says so in its tooltip.
// With `groups`, a row per group, `name | card, card`, a group within another named after it with ` › `, the cards show under them, in
// their order: each group of the first level a section of the page, `win-page-section`, its twisty, its name in capitals, and its count,
// which the bar of the sections of the page, `win-page-sections`, goes to and marks, a pill per group; the cards of a group within it
// under a smaller heading, and those in no group last, under Ungrouped, which has no pill; `folded` names the groups folded. A click on
// the head of a group folds it or opens it, and does nothing while the search holds a text; while the search holds a text, a group with
// no match is left out, its pill dimmed, the counts read `3 of 9`, and a folded group that holds a match shows open, folded again once
// the search is cleared
var THUMB = { least: 0.5 };

// The text with the first match of what is searched marked, escaped
function designMarked(text, query) {
  var at = query ? text.toLowerCase().indexOf(query) : -1;
  if (at < 0) {
    return escape(text);
  }
  return escape(text.slice(0, at)) + '<mark>' + escape(text.slice(at, at + query.length)) + '</mark>' + escape(text.slice(at + query.length));
}

// Shrinks a thumbnail into its box, inside the padding of the box: whole and centred when half its size or more fits, else at half its
// size from the top left, cut
function designFit(card) {
  var box = card.querySelector('.thumb');
  var stage = card.querySelector('.stage');
  // A drawing that is hidden has no size yet: it is fitted when it shows, by the observer
  if (!stage || !box.clientWidth || !stage.scrollWidth) {
    return;
  }
  var pad = parseFloat(getComputedStyle(box).paddingLeft) || 0;
  var width = stage.scrollWidth, height = stage.scrollHeight || 1;
  var scale = Math.min((box.clientWidth - 2 * pad) / width, (box.clientHeight - 2 * pad) / height, 1);
  var cut = scale < THUMB.least;
  scale = Math.max(scale, THUMB.least);
  var x = cut ? pad : (box.clientWidth - width * scale) / 2;
  var y = Math.max((box.clientHeight - height * scale) / 2, pad);
  stage.style.transform = 'translate(' + x + 'px, ' + y + 'px) scale(' + scale + ')';
}

customElements.define('win-design-components', component(function (element) {
  whenParsed(function () {
    var thumbs = Array.prototype.slice.call(element.children);
    var cards = rows(attribute(element, 'cards')).map(function (cells) {
      var thumb = (cells[6] || 'none').split(/\s+/);
      return { name: cells[0] || '', title: cells[1] || '', tag: cells[2] || '', clause: cells[3] || '', when: cells[4] || '', used: cells[5] || '',
        kind: thumb[0], width: thumb[1], drawn: thumb[0] === 'drawn' ? thumbs.shift() : null };
    });
    // The count of the section that holds it, its parent: one drawn as a thumbnail inside another sets none
    var section = element.parentElement && element.parentElement.tagName === 'WIN-PAGE-SECTION' ? element.parentElement : null;
    var count = section ? section.querySelector(':scope > .head .count') : null;
    element.innerHTML = '<div class="search"><span class="box">' + icon('filter') +
      '<input placeholder="Search the components" aria-label="Search the components" value="' + escape(attribute(element, 'search')) + '"></span></div>' +
      '<div class="grid"></div><p class="empty" hidden></p>';
    if (!cards.length) {
      element.innerHTML = '<p class="empty">None.</p>';
      return;
    }
    var input = element.querySelector('input');
    var grid = element.querySelector('.grid');
    // The groups, in their order, each with the names of its cards, and those folded
    var groups = rows(attribute(element, 'groups')).map(function (cells) {
      var path = (cells[0] || '').split('\u203a').map(function (part) { return part.trim(); });
      return { top: path[0], sub: path.slice(1).join(' \u203a '), names: (cells[1] || '').split(',').map(function (name) { return name.trim(); }) };
    });
    var folded = attribute(element, 'folded').split(',').map(function (name) { return name.trim(); }).filter(Boolean);
    var tops = [];
    var holder = null;
    var empty = element.querySelector('.empty');
    cards.forEach(function (card) {
      var node = document.createElement('div');
      node.className = 'card';
      node.title = 'A click opens the page of ' + card.name + ', a double click in a tab of its own';
      var box = '<div class="thumb">' + (card.drawn ? '<div class="stage"></div>' : card.kind === 'empty' ? '' : '<span class="none">' +
        (card.kind === 'window' ? 'Drawn in a window of its own' : 'No interaction context uses it') + '</span>') + '</div>';
      node.innerHTML = box + '<div class="meta"><div class="name"><b></b><code></code></div><p class="what"></p>' + (card.when ? '<p class="when"><b>When</b> <span></span></p>' : '') + (card.used ? '<div class="used">' + escape(card.used) + '</div>' : '') + '</div>';
      if (card.drawn) {
        var stage = node.querySelector('.stage');
        if (card.width) {
          stage.style.width = card.width + 'px';
        }
        stage.appendChild(card.drawn);
      }
      card.node = node;
      grid.appendChild(node);
    });
    // The pill of a group in the bar of the sections of the page, `win-page-sections`, if the page has one
    function pill(name) {
      var bar = (element.closest('win-frame') || document).querySelector('win-page-sections');
      return bar ? Array.prototype.find.call(bar.querySelectorAll('a[data-section]'), function (link) { return link.getAttribute('data-section') === name; }) : null;
    }
    if (groups.length) {
      holder = document.createElement('div');
      holder.className = 'groups';
      var placed = [];
      // A group of the first level is a section of the page, `win-page-section`, its head, its twisty, its name in capitals, and its count,
      // which the bar of the page goes to and marks as it does any section
      // The cards in no group are a group of their own, apart from any group named Ungrouped
      function topOf(name, loose) {
        var top = tops.filter(function (one) { return one.name === name && !one.loose === !loose; })[0];
        if (top) {
          return top;
        }
        top = { name: name, loose: !!loose, cards: [], node: document.createElement('win-page-section') };
        top.node.setAttribute('heading', name);
        top.node.setAttribute('count', '0');
        if (folded.indexOf(name) >= 0) {
          top.node.setAttribute('collapsed', '');
        }
        holder.appendChild(top.node);
        tops.push(top);
        return top;
      }
      function gridOf(list) {
        var one = document.createElement('div');
        one.className = 'grid';
        list.forEach(function (card) { one.appendChild(card.node); });
        return one;
      }
      groups.forEach(function (group) {
        var top = topOf(group.top);
        var cardsOf = cards.filter(function (card) { return group.names.indexOf(card.name) >= 0 && placed.indexOf(card) < 0; });
        placed = placed.concat(cardsOf);
        top.cards = top.cards.concat(cardsOf);
        if (group.sub) {
          var part = document.createElement('div');
          part.className = 'sub';
          part.innerHTML = '<div class="gsub"><span>' + escape(group.sub) + '</span><span class="n"></span></div>';
          part.appendChild(gridOf(cardsOf));
          part.cards = cardsOf;
          (top.subs = top.subs || []).push(part);
          top.node.appendChild(part);
        } else {
          top.node.insertBefore(gridOf(cardsOf), top.node.querySelector('.sub'));
        }
      });
      var loose = cards.filter(function (card) { return placed.indexOf(card) < 0; });
      if (loose.length) {
        var rest = topOf('Ungrouped', true);
        rest.cards = loose;
        rest.node.appendChild(gridOf(loose));
      }
      tops.forEach(function (top) {
        // The head of a group does nothing while the search holds a text, so that a group folded folds again once it is cleared
        top.node.addEventListener('click', function (event) {
          if (input.value.trim() && event.target.closest('.head') && event.target.closest('win-page-section') === top.node) {
            event.stopPropagation();
          }
        }, true);
        // The groups folded, as the head, the bar, or Collapse all leaves them, while the search holds no text; what the search changes
        // agrees with them once it is cleared
        new MutationObserver(function () {
          if (input.value.trim()) {
            return;
          }
          var at = folded.indexOf(top.name);
          if (top.node.hasAttribute('collapsed') && at < 0) {
            folded.push(top.name);
          } else if (!top.node.hasAttribute('collapsed') && at >= 0) {
            folded.splice(at, 1);
          }
        }).observe(top.node, { attributes: true, attributeFilter: ['collapsed'] });
      });
      grid.replaceWith(holder);
    }
    function draw() {
      var query = input.value.trim().toLowerCase();
      element.querySelector('.box').classList.toggle('on', !!query);
      var shown = 0;
      cards.forEach(function (card) {
        var hit = !query || [card.name, card.title, card.tag, card.clause, card.when].some(function (text) { return text.toLowerCase().indexOf(query) >= 0; });
        card.node.hidden = !hit;
        shown += hit ? 1 : 0;
        card.node.querySelector('.name b').innerHTML = designMarked(card.name, query);
        card.node.querySelector('.name code').innerHTML = designMarked(card.tag, query);
        card.node.querySelector('.what').innerHTML = designMarked(card.clause, query);
        if (card.when) {
          card.node.querySelector('.when span').innerHTML = designMarked(card.when, query);
        }
      });
      if (count) {
        count.textContent = query ? shown + ' of ' + cards.length : String(cards.length);
      }
      tops.forEach(function (top) {
        var hits = top.cards.filter(function (card) { return !card.node.hidden; }).length;
        var told = query ? hits + ' of ' + top.cards.length : String(top.cards.length);
        top.node.hidden = !hits;
        top.node.toggleAttribute('collapsed', !query && folded.indexOf(top.name) >= 0);
        top.node.setAttribute('count', told);
        var head = top.node.querySelector(':scope > .head .count');
        if (head) {
          head.textContent = told;
        }
        var link = top.loose ? null : pill(top.name);
        if (link) {
          var tally = link.querySelector('.count');
          if (tally) {
            tally.textContent = told;
          }
          link.classList.toggle('dim', !hits);
        }
        (top.subs || []).forEach(function (part) {
          var inside = part.cards.filter(function (card) { return !card.node.hidden; }).length;
          part.hidden = !inside;
          part.querySelector('.n').textContent = query ? inside + ' of ' + part.cards.length : String(part.cards.length);
        });
      });
      (holder || grid).hidden = !shown;
      empty.hidden = !!shown;
      empty.textContent = 'No component holds \u201c' + input.value.trim() + '\u201d';
      requestAnimationFrame(function () { cards.forEach(function (card) { designFit(card.node); }); });
    }
    input.addEventListener('input', draw);
    draw();
    // Fitted again whenever the section shows or changes its width, e.g. a drawing switched to, or the window sized
    new ResizeObserver(function () { cards.forEach(function (card) { designFit(card.node); }); }).observe(element);
  });
}));
