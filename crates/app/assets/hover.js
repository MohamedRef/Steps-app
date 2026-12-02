// Steps hover peeks (PARITY.md §6.3, §6.4): a small card that shows while
// the S Pen hovers (in range, not touching) or the mouse rests:
//   - over an element with data-peek: its text (a book page's quote, an MCQ
//     option's `why` after answering), with the page's figures above it
//     when the element has data-peek-figs ("look at the figure on p 5");
//   - over any English word that is in the glossary: its expansion.
// Settings turn pen and mouse peeks off per device: data-pen-hover="off" /
// data-mouse-hover="off" on <html>. A finger has no hover, so a tap on a
// glossary word in plain text, or on a plain element with data-peek, shows
// the same card, and the next tap or a scroll hides it (no dead
// highlighted words on the phone). The book page chip is a button that
// opens its own sheet.
// A finger or pen on the card itself keeps it open while it scrolls a long
// passage (the browser cancels the pointer when a scroll starts, and focus
// may leave the chip). After the finger lifts it stays a few seconds more,
// and a tap anywhere else closes it at once.
// Adapted from batna-app main: crates/app/assets/reader.js (pointer plumbing).
(() => {
  if (window.__stepsHover) return;
  const state = { exact: {}, lower: {}, courses: {}, unverified: "", timer: 0, shownFor: null };
  const card = document.createElement("div");
  card.className = "peek";
  card.setAttribute("role", "tooltip");
  card.hidden = true;
  document.body.appendChild(card);

  let pinned = false;
  let pressedHint = null;
  // A finger or pen is down on the card; and the timer that closes it a
  // little after that finger lifts.
  let held = false;
  let lingerTimer = 0;
  // True only while a finger or pen release has the card counting down:
  // a mouse wheel over a hovered or pinned card never starts the linger.
  let lingering = false;
  const LINGER_MS = 2000;
  const root = document.documentElement;
  const enabled = (type) =>
    (type === "pen" ? root.dataset.penHover : root.dataset.mouseHover) !== "off";

  // The word under the pointer, from the text itself: the DOM is Dioxus's,
  // so nothing is wrapped or changed.
  function wordAt(x, y) {
    let node, offset;
    if (document.caretPositionFromPoint) {
      const p = document.caretPositionFromPoint(x, y);
      if (!p) return null;
      node = p.offsetNode;
      offset = p.offset;
    } else if (document.caretRangeFromPoint) {
      const r = document.caretRangeFromPoint(x, y);
      if (!r) return null;
      node = r.startContainer;
      offset = r.startOffset;
    } else return null;
    if (!node || node.nodeType !== Node.TEXT_NODE) return null;
    const text = node.textContent;
    const isWord = (c) => /[A-Za-z0-9-]/.test(c);
    let a = offset, b = offset;
    while (a > 0 && isWord(text[a - 1])) a--;
    while (b < text.length && isWord(text[b])) b++;
    if (a === b) return null;
    // The caret lands beside the nearest letter: make sure the pointer is
    // really on the word, not in the margin next to it.
    const range = document.createRange();
    range.setStart(node, a);
    range.setEnd(node, b);
    const rect = range.getBoundingClientRect();
    if (x < rect.left - 2 || x > rect.right + 2 || y < rect.top - 2 || y > rect.bottom + 2) return null;
    return { word: text.slice(a, b).replace(/^-+|-+$/g, ""), rect, node, a };
  }

  // A word inside an element marked data-course (an item, a question, a
  // case, an oral prompt) reads that course's own meaning first (#318).
  function courseOf(node) {
    const el = node && (node.nodeType === Node.TEXT_NODE ? node.parentElement : node);
    const c = el && el.closest ? el.closest("[data-course]") : null;
    return c ? state.courses[c.dataset.course] : null;
  }

  function lookup(word, node) {
    if (!word) return null;
    const own = courseOf(node);
    if (own) {
      // null: the course keeps the word plain (a book mnemonic), no peek.
      if (own.exact && word in own.exact) return own.exact[word];
      const low = word.toLowerCase();
      if (own.lower && low in own.lower) return own.lower[low];
    }
    return state.exact[word] || state.lower[word.toLowerCase()] || null;
  }

  function show(text, note, rect, full = false, pictures = "") {
    card.classList.toggle("peek-full", full);
    card.textContent = "";
    // The figures a citation names (a JSON list): the book's pictures as
    // data: URLs, or the lesson's drawn SVG. The card is placed again once
    // a picture has its size.
    let figures = [];
    try { figures = pictures ? JSON.parse(pictures) : []; } catch (_) { figures = []; }
    for (const fig of Array.isArray(figures) ? figures : []) {
      if (typeof fig !== "string") continue;
      if (fig.startsWith("data:image/")) {
        const img = document.createElement("img");
        img.className = "peek-img";
        img.alt = "";
        img.src = fig;
        img.onload = () => { if (!card.hidden && img.parentElement === card) place(rect, full); };
        card.appendChild(img);
      } else if (fig.trimStart().startsWith("<svg")) {
        // Lesson content from the app's own pack, styled like its lesson figure.
        const box = document.createElement("div");
        box.className = "peek-svg ls-fig-svg";
        box.dir = "ltr";
        box.innerHTML = fig;
        card.appendChild(box);
      }
    }
    const body = document.createElement("span");
    body.className = "peek-text";
    body.lang = "en";
    body.dir = "auto";
    body.textContent = text;
    card.appendChild(body);
    if (note) {
      const n = document.createElement("small");
      n.className = "peek-note";
      n.textContent = note;
      card.appendChild(n);
    }
    card.hidden = false;
    card.scrollTop = 0;
    place(rect, full);
  }

  function place(rect, full) {
    const vw = window.innerWidth, vh = window.innerHeight;
    // Keep the trigger reachable even when a long passage is opened near
    // the centre of a small screen. The remaining text scrolls inside.
    const room = Math.max(rect.top - 16, vh - rect.bottom - 16, 1);
    card.style.maxBlockSize = full ? Math.min(room, vh * .6) + "px" : "";
    const w = card.offsetWidth, h = card.offsetHeight;
    let left = Math.min(Math.max(8, rect.left + rect.width / 2 - w / 2), vw - w - 8);
    let top = rect.top - h - 8;
    if (top < 8) top = Math.max(8, Math.min(rect.bottom + 4, vh - h - 8));
    card.style.left = left + "px";
    card.style.top = top + "px";
  }

  function hide() {
    clearTimeout(state.timer);
    clearTimeout(lingerTimer);
    lingering = false;
    held = false;
    card.hidden = true;
    pinned = false;
    state.shownFor = null;
  }

  function peekAt(x, y, target) {
    const el = target && target.closest ? target.closest("[data-peek]") : null;
    if (el && el.dataset.peek) {
      if (state.shownFor === el) return;
      state.shownFor = el;
      show(el.dataset.peek, el.dataset.peekNote || "", el.getBoundingClientRect(), el.classList.contains("inline-ref") || el.classList.contains("page"), el.dataset.peekFigs || "");
      return;
    }
    const hit = wordAt(x, y);
    const entry = hit && lookup(hit.word, hit.node);
    if (!entry) return hide();
    const key = hit.word + "@" + hit.a;
    if (state.shownFor === key) return;
    state.shownFor = key;
    show(entry[0], entry[1] ? "" : state.unverified, hit.rect);
  }

  document.addEventListener("pointermove", (e) => {
    // Hover is the mouse, or a pen in range that is not touching the screen.
    const hovering = e.pointerType === "mouse" || (e.pointerType === "pen" && e.buttons === 0);
    if (!hovering || pinned) return;
    if (card.contains(e.target)) { clearTimeout(state.timer); return; }
    if (!enabled(e.pointerType)) return hide();
    clearTimeout(state.timer);
    const { clientX: x, clientY: y, target } = e;
    state.timer = setTimeout(() => peekAt(x, y, target), e.pointerType === "pen" ? 60 : 250);
  }, { passive: true });
  // A mouse, pen or finger can pin the same hint. Native buttons such as
  // a footer page chip keep their own action, as do rows and answer controls.
  document.addEventListener("pointerdown", (e) => {
    if (card.contains(e.target)) {
      clearTimeout(lingerTimer);
      lingering = false;
      held = e.pointerType !== "mouse";
      return;
    }
    pressedHint = pinned ? state.shownFor : null;
    hide();
  }, { passive: true });
  document.addEventListener("click", (e) => {
    const t = e.target;
    if (!t?.closest || card.contains(t) || !window.getSelection()?.isCollapsed) return;
    const inline = t.closest("[data-inline-hint]");
    if (!inline && t.closest("button, a, input, textarea, select, summary, label, [role=button], .card-action")) return;
    const previous = e.detail === 0 ? (pinned ? state.shownFor : null) : pressedHint;
    pressedHint = null;
    const el = inline || t.closest("[data-peek]");
    if (el?.dataset.peek) {
      if (previous === el) return hide();
      state.shownFor = el;
      pinned = true;
      show(el.dataset.peek, el.dataset.peekNote || "", el.getBoundingClientRect(), Boolean(inline) || el.classList.contains("inline-ref"), el.dataset.peekFigs || "");
      return;
    }
    const hit = wordAt(e.clientX, e.clientY);
    const entry = hit && lookup(hit.word, hit.node);
    if (!entry) return;
    const key = hit.word + "@" + hit.a;
    if (previous === key && state.wordNode === hit.node) return hide();
    state.shownFor = key;
    state.wordNode = hit.node;
    pinned = true;
    show(entry[0], entry[1] ? "" : state.unverified, hit.rect);
  });
  // Lifting a finger that was on the card starts the short linger. A cancel
  // there is the browser taking over to scroll the card, not a dismissal.
  function release(e) {
    if (!held) return false;
    held = false;
    if (!card.hidden) {
      clearTimeout(lingerTimer);
      lingering = true;
      lingerTimer = setTimeout(hide, LINGER_MS);
    }
    return true;
  }
  document.addEventListener("pointerup", release, { passive: true });
  document.addEventListener("pointercancel", (e) => {
    if (!release(e) && !card.contains(e.target)) hide();
  }, { passive: true });
  // The pen lifting out of range, or the mouse leaving the window: the
  // pointer goes out to nothing. pointerleave doesn't bubble, so it is caught
  // on the way down, and only for the page itself, so crossing from one
  // element to the next doesn't blink the card. hide() also drops a peek
  // still waiting on its timer.
  document.addEventListener("pointerout", (e) => {
    if (e.pointerType !== "touch" && !e.relatedTarget) hide();
  }, { passive: true });
  document.addEventListener("pointerleave", (e) => {
    if (e.pointerType !== "touch" && e.target === root) hide();
  }, { passive: true, capture: true });
  // A scroll inside the card is him reading it: once the finger has let
  // go (or the browser cancelled it to scroll), each scroll restarts the
  // linger, so a long drag or a fling never closes it mid-read. A mouse
  // wheel starts no linger: the card stays until the pointer leaves.
  document.addEventListener("scroll", (e) => {
    if (!card.contains(e.target)) { hide(); return; }
    if (lingering && !held && !card.hidden) {
      clearTimeout(lingerTimer);
      lingerTimer = setTimeout(hide, LINGER_MS);
    }
  }, { passive: true, capture: true });
  document.addEventListener("focusout", e => {
    if (held || card.contains(e.relatedTarget)) return;
    if (e.target.closest?.("[data-inline-hint]")) hide();
  });
  window.addEventListener("blur", hide);
  // Android Back and screen changes take the peek's target away (#322).
  window.addEventListener("popstate", hide);

  window.__stepsHover = {
    // exact: { term: [text, approved] } for abbreviations and drugs;
    // lower: { lowercased drug: [text, approved] }.
    setGlossary(g, unverifiedNote) {
      state.exact = g.exact || {};
      state.lower = g.lower || {};
      state.unverified = unverifiedNote || "";
    },
    // { course: { exact, lower } }: each course's meanings that differ
    // from the shared table.
    setCourses(c) {
      state.courses = c || {};
    },
    hide,
    visible: () => !card.hidden,
  };
})();
