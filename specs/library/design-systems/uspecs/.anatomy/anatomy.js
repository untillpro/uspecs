// Written by the checker of the uspecs-specshub skill from its viewer; never edit it by hand
// The viewer of the anatomy of an interaction context, which the checker writes into <name>/.anatomy/anatomy.js of its design system, and each page links after
// its own data, ANATOMY: it outlines the part under the mouse, and shows what its component is and what it does there; a click pins
// a part, and the list under the drawing picks one. The tip shows the opening clause of each text, and the list the whole, its entry marked. The outline and the tip follow a pinned part as anything on the page scrolls, cut to what of
// it is in view. An interaction context with named drawings shows one of them, the one named after `#` in the address, or the first. A
// layout that gives the size of its screen draws the drawing inside the outline of a device, at that size
(function () {
  var stage = document.getElementById('anatomy-stage');
  var screen = stage.querySelector(':scope > .anatomy-device > .anatomy-screen');
  var device = screen ? screen.parentElement : null;
  var outline = document.getElementById('anatomy-outline');
  var tip = document.getElementById('anatomy-tip');
  var list = document.getElementById('anatomy-parts');
  var parts = ANATOMY.parts;
  var drawings = Array.prototype.slice.call((screen || stage).querySelectorAll(':scope > .anatomy-drawing'));
  var pinned = null;
  // Where the tip of the pinned part points, from the top left of the part: the point clicked, or none for the corner below it
  var anchor = null;

  // A switch per dimension with more than one value, the named drawings of the interaction context, and the themes and the layouts of the
  // channel; a click applies its value
  function switcher(label, names, current, apply) {
    if (!names || names.length < 2) {
      return;
    }
    var group = document.createElement('div');
    group.className = 'anatomy-switch';
    group.setAttribute('role', 'group');
    group.setAttribute('aria-label', label);
    group.appendChild(text('span', 'anatomy-switch-label', label));
    names.forEach(function (name) {
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = name;
      button.setAttribute('aria-pressed', String(current === name));
      button.addEventListener('click', function () {
        apply(name);
        group.querySelectorAll('button').forEach(function (other) {
          other.setAttribute('aria-pressed', String(other === button));
        });
        fit();
        if (pinned) {
          show(pinned);
        }
      });
      group.appendChild(button);
    });
    document.getElementById('anatomy-switches').appendChild(group);
  }

  // The theme or the layout, an attribute of <html>, and, with it, what else it changes
  function attributeSwitch(label, attribute, names, then) {
    switcher(label, names, document.documentElement.getAttribute(attribute), function (name) {
      document.documentElement.setAttribute(attribute, name);
      if (then) {
        then(name);
      }
    });
  }

  // The outline of the device at the size of the screen of a layout, or none for a layout with no size
  function outlineDevice(layout) {
    if (!device) {
      return;
    }
    var size = (ANATOMY.sizes || {})[layout];
    device.toggleAttribute('data-off', !size);
    screen.style.width = size ? size[0] + 'px' : '';
    screen.style.height = size ? size[1] + 'px' : '';
  }

  // What shows: the named drawing shown, or the stage, with no named drawings
  function drawn() {
    return drawings.filter(function (drawing) { return !drawing.hidden; })[0] || screen || stage;
  }

  // Show a named drawing, and list its parts; a part pinned in another drawing is let go
  function select(name) {
    drawings.forEach(function (drawing) {
      drawing.hidden = drawing.getAttribute('data-drawing') !== name;
    });
    if (pinned && !drawn().contains(pinned)) {
      pinned = null;
      hide();
    }
    listParts();
  }

  // A drawing wider than the stage, such as the screen of a tablet, is scaled down to fit it, so that it shows whole; in the outline of a
  // device, the outline whole
  function fit() {
    var style = getComputedStyle(stage);
    var room = stage.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    var outlined = device && !device.hasAttribute('data-off');
    if (device) {
      device.style.zoom = '';
      if (outlined && device.offsetWidth > room) {
        device.style.zoom = String(room / device.offsetWidth);
      }
    }
    Array.prototype.forEach.call(drawn().children, function (drawing) {
      drawing.style.zoom = '';
      if (!outlined && drawing.offsetWidth > room) {
        drawing.style.zoom = String(room / drawing.offsetWidth);
      }
    });
  }

  function partOf(target) {
    for (var element = target; element && element !== stage; element = element.parentElement) {
      if (parts[element.tagName.toLowerCase()]) {
        return element;
      }
    }
    return null;
  }

  function text(tag, className, value) {
    var element = document.createElement(tag);
    element.className = className;
    element.textContent = value;
    return element;
  }

  // Whether an ancestor is the containing block of a box: always for a box in the flow; for one positioned `absolute`, an ancestor that is
  // positioned or transformed; for one `fixed`, one that is transformed
  function contains(ancestor, position) {
    if (position !== 'absolute' && position !== 'fixed') {
      return true;
    }
    var style = getComputedStyle(ancestor);
    var transformed = style.transform !== 'none' || style.filter !== 'none' || /paint|layout|strict|content/.test(style.contain);
    return transformed || (position === 'absolute' && style.position !== 'static');
  }

  // What of a box is in view: the box cut by each ancestor that clips or scrolls what is in it, and by the window; null when nothing is. An
  // ancestor clips only what it contains: a part positioned over a frame, such as a layer, escapes the scrolling content of the frame, which
  // is not in the chain of its containing blocks
  function visible(element, box) {
    var seen = { left: box.left, top: box.top, right: box.right, bottom: box.bottom };
    var position = getComputedStyle(element).position;
    for (var parent = element.parentElement; parent; parent = parent.parentElement) {
      if (!contains(parent, position)) {
        continue;
      }
      var style = getComputedStyle(parent);
      position = style.position;
      if (style.overflowX !== 'visible' || style.overflowY !== 'visible') {
        var clip = parent.getBoundingClientRect();
        seen = { left: Math.max(seen.left, clip.left), top: Math.max(seen.top, clip.top), right: Math.min(seen.right, clip.right), bottom: Math.min(seen.bottom, clip.bottom) };
      }
    }
    seen = { left: Math.max(seen.left, 0), top: Math.max(seen.top, 0), right: Math.min(seen.right, window.innerWidth), bottom: Math.min(seen.bottom, window.innerHeight) };
    return seen.right > seen.left && seen.bottom > seen.top ? seen : null;
  }

  // Outline a part and show its tip at a point, or, with none, at its anchor, or at the corner below it, kept within what of it is in view
  function show(element, x, y) {
    var part = parts[element.tagName.toLowerCase()];
    var box = element.getBoundingClientRect();
    var seen = visible(element, box);
    if (!seen) {
      hide();
      return;
    }
    outline.style.display = 'block';
    outline.style.left = (seen.left - 3) + 'px';
    outline.style.top = (seen.top - 3) + 'px';
    outline.style.width = (seen.right - seen.left + 6) + 'px';
    outline.style.height = (seen.bottom - seen.top + 6) + 'px';
    var is = summary(part.is), does = summary(part.does || '');
    tip.replaceChildren(text('div', 'anatomy-tip-name', part.name), text('div', 'anatomy-tip-is', is));
    if (does) {
      tip.appendChild(text('div', 'anatomy-tip-does', does));
    }
    if (is !== part.is || does !== (part.does || '')) {
      tip.appendChild(text('div', 'anatomy-tip-more', 'More under Parts'));
    }
    mark(element);
    tip.style.display = 'block';
    if (x === undefined) {
      var at = element === pinned && anchor ? anchor : { x: Math.min(box.width, 40), y: box.height };
      x = Math.min(Math.max(box.left + at.x, seen.left), seen.right);
      y = Math.min(Math.max(box.top + at.y, seen.top), seen.bottom);
    }
    var left = x + 14;
    var top = y + 16;
    if (left + tip.offsetWidth > window.innerWidth - 8) {
      left = Math.max(8, x - tip.offsetWidth - 14);
    }
    if (top + tip.offsetHeight > window.innerHeight - 8) {
      top = Math.max(8, y - tip.offsetHeight - 12);
    }
    tip.style.left = left + 'px';
    tip.style.top = top + 'px';
  }

  function hide() {
    outline.style.display = 'none';
    tip.style.display = 'none';
    mark(null);
  }

  // The opening clause of a text, which the tip shows, the whole being in the list of the parts: up to its first `.`, `;`, or `:` that ends a
  // clause, outside backticks, and not that of `e.g.`, `i.e.`, or `etc.`, as the checker cuts it (DesignComponent-BR-5, Part-BR-4)
  function summary(value) {
    var code = false;
    for (var index = 0; index < value.length; index++) {
      var char = value.charAt(index);
      if (char === '`') {
        code = !code;
      } else if (!code && '.;:'.indexOf(char) >= 0 && (index + 1 === value.length || /\s/.test(value.charAt(index + 1)))) {
        if (char === '.' && /\b(e\.g|i\.e|etc)$/.test(value.slice(0, index))) {
          continue;
        }
        return value.slice(0, index);
      }
    }
    return value;
  }

  // The entry of a part in the list under the drawing marked while its part is outlined
  function mark(element) {
    var tag = element ? element.tagName.toLowerCase() : '';
    list.querySelectorAll('li').forEach(function (item) {
      item.classList.toggle('anatomy-part-on', item.getAttribute('data-tag') === tag);
    });
  }

  stage.addEventListener('mousemove', function (event) {
    if (pinned) {
      return;
    }
    var element = partOf(event.target);
    if (element) {
      show(element, event.clientX, event.clientY);
    } else {
      hide();
    }
  });
  stage.addEventListener('mouseleave', function () {
    if (!pinned) {
      hide();
    }
  });
  stage.addEventListener('click', function (event) {
    event.preventDefault();
    pinned = partOf(event.target);
    if (pinned) {
      var box = pinned.getBoundingClientRect();
      anchor = { x: event.clientX - box.left, y: event.clientY - box.top };
      show(pinned, event.clientX, event.clientY);
    } else {
      hide();
    }
  });
  document.addEventListener('click', function (event) {
    if (!stage.contains(event.target) && !list.contains(event.target)) {
      pinned = null;
      hide();
    }
  });

  // The list of the parts of what shows, each once, in the order of the drawing
  function listParts() {
    var seen = {};
    list.replaceChildren();
    drawn().querySelectorAll('*').forEach(function (element) {
      var tag = element.tagName.toLowerCase();
      if (!parts[tag] || seen[tag]) {
        return;
      }
      seen[tag] = true;
      var button = document.createElement('button');
      button.type = 'button';
      button.appendChild(text('span', 'anatomy-part-name', parts[tag].name));
      button.appendChild(text('span', 'anatomy-part-is', parts[tag].is));
      if (parts[tag].does) {
        button.appendChild(text('span', 'anatomy-part-does', parts[tag].does));
      }
      button.addEventListener('click', function () {
        pinned = element;
        anchor = null;
        element.scrollIntoView({ block: 'nearest' });
        show(element);
      });
      var item = document.createElement('li');
      item.setAttribute('data-tag', tag);
      item.appendChild(button);
      list.appendChild(item);
    });
  }

  var asked = decodeURIComponent(location.hash.slice(1));
  var first = (ANATOMY.drawings || []).indexOf(asked) >= 0 ? asked : (ANATOMY.drawings || [])[0];
  switcher('Drawing', ANATOMY.drawings, first, select);
  attributeSwitch('Theme', 'data-theme', ANATOMY.themes);
  attributeSwitch('Layout', 'data-layout', ANATOMY.layouts, outlineDevice);
  outlineDevice(document.documentElement.getAttribute('data-layout'));
  if (first) {
    select(first);
  } else {
    listParts();
  }
  fit();

  // A scroll anywhere, of the window or inside the drawing, such as a form layer that scrolls on its own, moves the pinned part: scroll events
  // do not bubble, so the document listens to them as they go down; a part outlined under the mouse is let go, until the mouse moves
  document.addEventListener('scroll', function () {
    if (pinned) {
      show(pinned);
    } else {
      hide();
    }
  }, { capture: true, passive: true });
  window.addEventListener('resize', function () {
    fit();
    if (pinned) {
      show(pinned);
    }
  });
})();
