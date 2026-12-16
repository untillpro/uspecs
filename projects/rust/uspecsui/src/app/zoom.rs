//! The zoom, the same wherever something is zoomed. Each window whole, its text and its icons, as a browser zooms a page: by Ctrl and `+`,
//! `-`, or `0`, Cmd on macOS, and by the wheel with Ctrl over anything but a diagram or a drawing; one zoom for every window of the app, a
//! setting, which `ZoomBubble` shows for a moment. And a diagram, `ZOOM_SCRIPT`, wherever it is drawn, by its Zoom out, Zoom in, and Fit,
//! and by the wheel at the pointer: with Ctrl on a page, which the wheel alone scrolls, and alone where the diagram fills its window. A
//! drag moves it. A drawing of the design, in a frame of its own, `drawing.rs`, has the same buttons and the same wheel.

use super::*;

/// Sets the zoom of the window that this runs in.
pub(super) fn zoom_window(zoom: Zoom) {
    if let Err(error) = dioxus::desktop::window().webview.zoom(zoom.scale()) {
        tracing::error!("the window was not zoomed to {}%: {error}", zoom.percent());
    }
}

/// How long the bubble shows the zoom once it has changed, or the pointer has left it.
const BUBBLE: Duration = Duration::from_secs(3);

/// The zoom of the main window, and of every other one as it changes; the window of an ER diagram hears of it with the settings. Gives
/// how many times it was asked for in this window, for the bubble.
pub(super) fn use_window_zoom(state: State) -> Signal<u32> {
    let zoom = use_memo(move || state.settings.read().zoom);
    use_effect(move || {
        zoom_window(zoom());
        crate::anatomy::zoom_all(zoom().scale());
    });
    use_zoom_input(move |step| zoom_by(state, step))
}

/// A step of the zoom: the next zoom up, 1, or down, -1, or none, 0; saved with the settings.
pub(super) fn zoom_by(state: State, step: i8) {
    let current = *state.settings.peek();
    let next = current.zoom.stepped(step);
    if next != current.zoom {
        change_settings(state.settings, Settings { zoom: next, ..current });
    }
}

/// Tells of the steps of the zoom of a window, 1, -1, or 0, by its keys, pressed in it or in the frame of a drawing, and by the wheel; and
/// gives how many there were, a step past the last one too, as the bubble says then that there is no more.
pub(super) fn use_zoom_input(mut asked_for: impl FnMut(i8) + 'static) -> Signal<u32> {
    let mut asked = use_signal(|| 0_u32);
    use_hook(move || {
        spawn(async move {
            let mut steps = document::eval(&format!("{WINDOW_ZOOM_SCRIPT}\nwindow.shWindowZoom((step) => dioxus.send(step));\nawait new Promise(() => {{}});"));
            while let Ok(step) = steps.recv::<i8>().await {
                asked_for(step);
                asked += 1;
            }
        });
    });
    asked
}

/// The zoom of the window, at its top right, over everything, as a browser shows it: for a moment after each step asked for, and as long as
/// the pointer is on it; with Zoom out, Zoom in, and Reset.
#[component]
pub(super) fn ZoomBubble(zoom: ReadSignal<Zoom>, asked: Signal<u32>, on_step: EventHandler<i8>) -> Element {
    let mut shown = use_signal(|| false);
    let mut over = use_signal(|| false);
    use_effect(move || {
        let turn = asked();
        if turn == 0 {
            return;
        }
        shown.set(true);
        spawn(async move {
            tokio::time::sleep(BUBBLE).await;
            if *asked.peek() == turn && !*over.peek() {
                shown.set(false);
            }
        });
    });
    if !shown() {
        return rsx! {};
    }
    let mut step = move |step: i8| {
        on_step.call(step);
        asked += 1;
    };
    rsx! {
        div {
            class: "sh-zoom",
            role: "status",
            onmouseenter: move |_| over.set(true),
            onmouseleave: move |_| {
                over.set(false);
                asked += 1;
            },
            span { class: "n", "{zoom().percent()}%" }
            button { class: "sh-iconbtn", title: "Zoom out (Ctrl+-)", aria_label: "Zoom out", onclick: move |_| step(-1), {icon("minus")} }
            button { class: "sh-iconbtn", title: "Zoom in (Ctrl++)", aria_label: "Zoom in", onclick: move |_| step(1), {icon("plus")} }
            button { class: "sh-btn", title: "Back to 100% (Ctrl+0)", onclick: move |_| step(0), "Reset" }
        }
    }
}

/// The zoom of a window: `shWindowZoom(send)` sends a step, 1, -1, or 0, for each of its keys, and for each notch of the wheel with Ctrl over
/// anything but a diagram or a drawing, which zoom themselves. What the wheel starts over, it zooms until it pauses, whatever comes under
/// the pointer, as the page moves under it while the window is zoomed. `shWheelOn(frame)` says whether a notch over the frame of a
/// drawing, which the frame tells, is for that drawing.
pub(super) const WINDOW_ZOOM_SCRIPT: &str = r#"window.shWindowZoom = function (send) {
  var STEPS = { '+': 1, '=': 1, '-': -1, '_': -1, '0': 0 };
  var OWN = '.sh-er-view, .sh-diagram-stage, .sh-diagram-tools, .sh-diagram-view, .sh-diagram-bar, .sh-drawing iframe';
  // How long the wheel rests before it starts anew; and how far it turns for a step: a notch is 100 at 100%, and 33 at 300%, while a
  // pinch on a touch pad comes as a wheel with Ctrl, in small parts
  var PAUSE = 400, NOTCH = 30;
  var whole = {}, on = null, at = 0, turned = 0;

  // What the wheel zooms, what it is over when it starts
  function zooms(over) {
    var now = performance.now();
    if (!on || now - at > PAUSE) { on = over; turned = 0; }
    at = now;
    return on;
  }
  window.shWheelOn = function (frame) { return zooms(frame) === frame; };

  // Before the diagram under the pointer
  window.addEventListener('wheel', function (event) {
    if (!event.ctrlKey && !event.metaKey) return;
    var over = event.target.closest && event.target.closest(OWN) || whole;
    var zoomed = zooms(over);
    if (zoomed !== whole && zoomed === over) return;
    event.preventDefault();
    event.stopPropagation();
    if (zoomed !== whole) return;
    turned += event.deltaY;
    if (Math.abs(turned) < NOTCH) return;
    send(turned < 0 ? 1 : -1);
    turned = 0;
  }, { capture: true, passive: false });

  window.addEventListener('keydown', function (event) {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || !(event.key in STEPS)) return;
    event.preventDefault();
    send(STEPS[event.key]);
  });

  window.addEventListener('message', function (event) {
    var data = event.data;
    if (!data) return;
    if (data.uspecsuiKey in STEPS) send(STEPS[data.uspecsuiKey]);
    if (data.uspecsuiDrawing && data.by && zooms(document.getElementById(data.uspecsuiDrawing)) === whole) send(data.by);
  });
};"#;

/// The buttons of the zoom of an ER diagram, in this order everywhere, what each does a call of its script.
pub(super) fn zoom_tools(title: impl Fn(&str, &str) -> String) -> Element {
    let tool = |name: &'static str, title: String, act: &'static str| {
        rsx! {
            button { class: "sh-iconbtn", title: "{title}", aria_label: "{title}", onclick: move |_| { let _ = document::eval(act); }, {icon(name)} }
        }
    };
    rsx! {
        span { class: "tools",
            {tool("minus", title("Zoom out", "-"), "window.shEr.zoom(0.8);")}
            {tool("plus", title("Zoom in", "+"), "window.shEr.zoom(1.25);")}
            {tool("fit", title("Fit", "0"), "window.shEr.fit();")}
        }
    }
}

/// The zoom of a diagram, for every script that draws one: `shZoom(view, options)` zooms and moves the `svg` in a view, and gives its
/// `zoom(by)`, `fit()`, `place()`, and `moved()`. `options.home()` is where the diagram is when it is fit, `{ scale, x, y }`, or null while
/// there is none; `options.page` says that the view is on a page, which the wheel alone scrolls; and `options.pressed(target, event)`
/// hears of a press that moved nothing, so a click.
pub(super) const ZOOM_SCRIPT: &str = r#"window.shZoom = window.shZoom || function (view, options) {
  var at = null, moved = false, drag = null;

  function drawn() { return view.querySelector(':scope > svg'); }

  function place() {
    var svg = drawn();
    if (svg && at) svg.style.transform = 'translate(' + at.x + 'px, ' + at.y + 'px) scale(' + at.scale + ')';
  }

  // A drag goes on from where the diagram is now, once it was zoomed or fit under it
  function follow() {
    if (drag) { drag.from = at; drag.px = drag.x; drag.py = drag.y; }
  }

  function fit() {
    at = options.home();
    moved = false;
    follow();
    place();
  }

  // At a point of the window, the middle of the view when none is given
  function zoom(by, x, y) {
    var svg = drawn();
    if (!svg || !at) return;
    var room = view.getBoundingClientRect(), box = svg.getBoundingClientRect();
    if (x === undefined) { x = room.left + room.width / 2; y = room.top + room.height / 2; }
    var scale = Math.min(10, Math.max(0.1, at.scale * by)), ratio = 1 - scale / at.scale;
    at = { scale: scale, x: at.x + (x - box.left) * ratio, y: at.y + (y - box.top) * ratio };
    moved = true;
    follow();
    place();
  }

  view.addEventListener('wheel', function (event) {
    var held = event.ctrlKey || event.metaKey;
    if (options.page && !held) return;
    event.preventDefault();
    // A pinch on a touch pad comes as a wheel with Ctrl, in small steps
    zoom(Math.exp(-event.deltaY * (held && Math.abs(event.deltaY) < 50 ? 0.01 : 0.0015)), event.clientX, event.clientY);
  }, { passive: false });

  function end() {
    drag = null;
    view.classList.remove('moving');
  }
  view.addEventListener('pointerdown', function (event) {
    if (event.button) return;
    drag = { target: event.target, px: event.clientX, py: event.clientY, x: event.clientX, y: event.clientY, from: at, far: false };
  });
  // Nor does the browser drag a link of the diagram
  view.addEventListener('dragstart', function (event) { event.preventDefault(); });
  view.addEventListener('pointermove', function (event) {
    if (!drag) return;
    if (!event.buttons) { end(); return; }
    drag.x = event.clientX;
    drag.y = event.clientY;
    var x = drag.x - drag.px, y = drag.y - drag.py;
    if (!drag.far && Math.abs(x) + Math.abs(y) <= 4) return;
    // Only once it is a drag, as a click on a link of the diagram would go to the view
    if (!drag.far) view.setPointerCapture(event.pointerId);
    drag.far = true;
    view.classList.add('moving');
    if (!drag.from || !at) return;
    at = { scale: at.scale, x: drag.from.x + x, y: drag.from.y + y };
    moved = true;
    place();
  });
  view.addEventListener('pointerup', function (event) {
    var last = drag;
    end();
    if (last && !last.far && options.pressed) options.pressed(last.target, event);
  });
  view.addEventListener('pointercancel', end);

  return { fit: fit, zoom: zoom, place: place, moved: function () { return moved; } };
};
"#;
