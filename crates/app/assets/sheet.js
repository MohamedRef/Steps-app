// Steps info sheet gestures (crates/app/src/sheet.rs). Adapted from
// batna-app main: crates/app/assets/sheet.js.
//   handle : drag freely; let go near a stop (peek / half / near full) and
//            it settles there; fling up or down to the next stop; drag or
//            fling below the peek to close. Double-tap toggles half ↔ full.
//            Arrow keys step between stops, Home/End jump to the ends,
//            Enter toggles half ↔ full.
//   body   : scrolled to the top, pulling down drags the sheet too.
//   Esc    : closes the sheet before anything under it.
//   outside: a tap outside the sheet closes it (and does nothing else).
//   focus  : an opened sheet takes the focus; closed, it (or a modal
//            dialog) gives it back to the control that opened it.
//   side   : from 1100px wide (sheet.css) the sheet is a full-height side
//            panel beside the content: no resizing, and a tap outside is
//            an ordinary tap (nothing is covered, so nothing to dismiss).
// The size is a fraction of the window height (--sheet-f), remembered for
// the next sheet. Listeners are delegated from document, installed once.
if (!window.__stepsSheetInit) {
  window.__stepsSheetInit = true;
  const KEY = "steps.sheet.f";

  // Until he picks a size, a sheet is as tall as its content (at most
  // half the window). Once he has dragged it, it keeps the height he chose,
  // even when its content is shorter, so a drag always does something.
  let last = 0.56;
  let chosen = false;
  try {
    const v = Number(localStorage.getItem(KEY));
    if (v >= STOPS[0] && v <= MAX) {
      last = v;
      chosen = true;
    }
  } catch (_) {}
  const remember = (f) => {
    last = f;
    chosen = true;
    try { localStorage.setItem(KEY, String(f)); } catch (_) {}
  };

  const vh = () => window.innerHeight || document.documentElement.clientHeight;
  const sheets = () => [...document.querySelectorAll(".bsheet")];
  const clamp = (f) => Math.min(MAX, Math.max(0.05, f));
  // The fraction the sheet really covers (short content stays short).
  const shown = (el) => el.offsetHeight / vh();
  const reduced = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
  // The side panel of wide windows (sheet.css, 1100px).
  const side = () => matchMedia("(min-width: 1100px)").matches;

  // The sheet floats over the page (Mohamed, 2026-10-29: it overlays the
  // content, it never pushes it up), so it adds no room under the page and
  // scrolls nothing. `data-sheet` only says one is open.
  const room = () => {
    const open = sheets().some((el) => !el.classList.contains("closing"));
    if (open) document.documentElement.dataset.sheet = "open";
    else delete document.documentElement.dataset.sheet;
  };

  const setF = (el, f, settle) => {
    el.classList.toggle("settling", !!settle && !reduced());
    el.style.setProperty("--sheet-f", clamp(f).toFixed(4));
    if (settle) setTimeout(room, 260);
    else room();
  };

  const close = (el) => {
    if (el.classList.contains("closing")) return;
    const btn = el.querySelector("[data-sheet-close]");
    if (reduced()) {
      btn?.click();
      return;
    }
    el.classList.add("closing");
    room();
    setTimeout(() => btn?.click(), 170);
  };

  // Settle after a drag: fling to the next stop, else stay where let go
  // unless a stop is near. Below the floor, close.
  const settle = (el, f, v) => {
    const next = sheetStop(f, v);
    if (next === null) close(el);
    else land(el, next);
  };
  const land = (el, f) => {
    el.classList.add("sized");
    setF(el, f, true);
    remember(clamp(f));
  };

  // ---- dragging: pointer on the handle, touch on the body ----
  let drag = null; // { el, y0, f0, t, y, v, moved, kind }

  const start = (el, y) => {
    drag = { el, y0: y, f0: shown(el), y, t: performance.now(), v: 0, moved: false };
    el.classList.add("dragging", "sized");
    el.classList.remove("settling");
  };
  const move = (y) => {
    const now = performance.now();
    const dt = Math.max(1, now - drag.t);
    // Smoothed velocity, positive downwards.
    drag.v = 0.7 * ((y - drag.y) / dt) + 0.3 * drag.v;
    drag.y = y;
    drag.t = now;
    if (Math.abs(y - drag.y0) > 4) drag.moved = true;
    setF(drag.el, drag.f0 - (y - drag.y0) / vh(), false);
  };
  const end = () => {
    const d = drag;
    drag = null;
    d.el.classList.remove("dragging");
    if (d.moved) settle(d.el, d.f0 - (d.y - d.y0) / vh(), d.v);
    return d;
  };

  let lastTap = 0;
  document.addEventListener("pointerdown", (e) => {
    const grip = e.target instanceof Element && e.target.closest(".bsheet-grip, .bsheet-head");
    if (!grip || e.button > 0 || e.target.closest("button") || side()) return;
    const el = grip.closest(".bsheet");
    if (!el) return;
    e.preventDefault();
    grip.setPointerCapture?.(e.pointerId);
    start(el, e.clientY);
  });
  document.addEventListener("pointermove", (e) => {
    if (drag && drag.kind !== "touch") move(e.clientY);
  });
  const up = () => {
    if (!drag || drag.kind === "touch") return;
    const d = end();
    if (d.moved) return;
    // A tap on the handle: a double tap toggles half and near full.
    const now = performance.now();
    if (now - lastTap < 350) {
      const f = shown(d.el);
      land(d.el, f < (STOPS[1] + STOPS[2]) / 2 ? STOPS[2] : STOPS[1]);
      lastTap = 0;
    } else {
      lastTap = now;
    }
  };
  document.addEventListener("pointerup", up);
  document.addEventListener("pointercancel", up);

  // Pull-down from the top of the body. Touch events, because the body
  // must keep scrolling natively until the pull starts.
  let pull = null; // { el, body, y0 }
  document.addEventListener(
    "touchstart",
    (e) => {
      const body = e.target instanceof Element && e.target.closest(".bsheet-body");
      const el = body?.closest(".bsheet");
      if (!el || e.touches.length > 1 || side()) return;
      pull = { el, body, y0: e.touches[0].clientY };
    },
    { passive: true },
  );
  document.addEventListener(
    "touchmove",
    (e) => {
      if (!pull) return;
      const y = e.touches[0].clientY;
      if (!drag) {
        if (pull.body.scrollTop > 0 || y - pull.y0 < 8) {
          if (pull.y0 - y > 8) pull = null; // scrolling up: leave it be
          return;
        }
        start(pull.el, y);
        drag.kind = "touch";
      }
      e.preventDefault();
      move(y);
    },
    { passive: false },
  );
  const touchEnd = () => {
    if (drag && drag.kind === "touch") end();
    pull = null;
  };
  document.addEventListener("touchend", touchEnd);
  document.addEventListener("touchcancel", touchEnd);

  // ---- keyboard (on window, before the app's shortcuts on document) ----
  window.addEventListener("keydown", (e) => {
    const grip = e.target instanceof Element && e.target.closest(".bsheet-grip");
    if (!grip || side()) return;
    const el = grip.closest(".bsheet");
    if (!el) return;
    const f = shown(el);
    let to = null;
    if (e.key === "ArrowUp") to = STOPS.find((s) => s > f + 0.02) ?? MAX;
    else if (e.key === "ArrowDown") to = [...STOPS].reverse().find((s) => s < f - 0.02) ?? STOPS[0];
    else if (e.key === "Home") to = MAX;
    else if (e.key === "End") to = STOPS[0];
    else if (e.key === "Enter" || e.key === " ") to = f < (STOPS[1] + STOPS[2]) / 2 ? STOPS[2] : STOPS[1];
    if (to !== null) {
      e.preventDefault();
      e.stopPropagation();
      land(el, to);
    }
  }, true);
  // Esc closes the sheet first: the page under it is not modal, so the
  // app's shortcuts would otherwise act on it.
  window.addEventListener("keydown", (e) => {
    if (e.key !== "Escape" || e.altKey || e.ctrlKey || e.metaKey) return;
    if (document.querySelector("[role=dialog][aria-modal=true]")) return;
    const el = sheets().find((s) => !s.classList.contains("closing"));
    if (!el) return;
    e.preventDefault();
    e.stopPropagation();
    close(el);
  }, true);

  // ---- a tap outside closes it (Mohamed, 2026-11-03) ----
  // The page under the sheet still scrolls (a scroll is no click), but a
  // tap anywhere outside closes the sheet and does nothing else, so a tap
  // meant to dismiss never answers a question or leaves the screen. A tap
  // on something that opens a sheet or menu (a "ص N" chip, the
  // abbreviations chip, the course chip) still works: it opens its own
  // sheet in place of this one. Taps inside another dialog, menu, peek
  // card or backdrop are theirs. Keyboard and scripted clicks don't count.
  const PASS = "[aria-haspopup], [role=dialog], [role=menu], [role=tooltip], [class*=backdrop], [class*=scrim]";
  window.addEventListener("click", (e) => {
    if (!e.isTrusted || e.detail === 0 || side()) return;
    const t = e.target instanceof Element ? e.target : null;
    if (!t || t.closest(".bsheet") || t.closest(PASS)) return;
    const open = sheets().filter((s) => !s.classList.contains("closing"));
    if (!open.length) return;
    e.preventDefault();
    e.stopPropagation();
    open.forEach(close);
  }, true);

  // ---- a sheet opens ----
  // One sheet at a time; it opens at the size last left, over the page.
  // Focus: an opened info sheet takes the focus (so a keyboard or screen
  // reader lands in it). When the last info sheet or modal dialog (the
  // note sheet, the update sheet …) closes and the focus fell to the page,
  // it goes back to the control that opened it. The opener is the last
  // control focused or tapped outside them (WebKit doesn't focus a tapped
  // button).
  const LAYER = ".bsheet, [role=dialog][aria-modal=true]";
  let opener = null;
  const noteOpener = (e) => {
    const t = e.target instanceof Element ? e.target : null;
    if (!t || t.closest(LAYER)) return;
    opener = e.type === "focusin" ? t : t.closest("button, a[href], [role=button], [tabindex], input, select, textarea") || opener;
  };
  window.addEventListener("focusin", noteOpener, true);
  window.addEventListener("pointerdown", noteOpener, true);
  const takeFocus = (el) => {
    if (!el.contains(document.activeElement)) el.focus({ preventScroll: true });
  };
  // Only right after a layer closed, never on another page change.
  let layerOpen = false;
  const giveFocusBack = () => {
    if (document.querySelector(LAYER)) {
      layerOpen = true;
      return;
    }
    if (!layerOpen) return;
    layerOpen = false;
    const a = document.activeElement;
    const el = opener;
    if (a && a !== document.body && a !== document.documentElement) return;
    if (el?.isConnected && el.getClientRects().length && !el.disabled) el.focus({ preventScroll: true });
  };
  const opened = (el) => {
    takeFocus(el);
    for (const other of sheets()) {
      if (other !== el) other.querySelector("[data-sheet-close]")?.click();
    }
    el.classList.toggle("sized", chosen);
    setF(el, last, false);
    requestAnimationFrame(() => room());
  };
  new MutationObserver((records) => {
    let changed = false;
    for (const r of records) {
      for (const n of r.addedNodes) {
        if (!(n instanceof Element)) continue;
        const el = n.classList.contains("bsheet") ? n : n.querySelector(".bsheet");
        if (el) opened(el);
      }
      if (r.removedNodes.length) changed = true;
    }
    if (changed) room();
    giveFocusBack();
  }).observe(document.body, { childList: true, subtree: true });
  // Content inside changes height (another page opened in the same sheet).
  if (window.ResizeObserver) {
    const ro = new ResizeObserver(() => room());
    new MutationObserver(() => sheets().forEach((el) => ro.observe(el))).observe(document.body, {
      childList: true,
      subtree: true,
    });
  }
  window.addEventListener("resize", room);
}
