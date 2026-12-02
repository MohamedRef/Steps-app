// Headless regression tests for the *production* Android Back and Settings
// keyboard boundary scripts. No browser, emulator or third-party npm deps.
import assert from 'node:assert/strict';
import test from 'node:test';
import vm from 'node:vm';
import { readFileSync } from 'node:fs';
import sharedShell from './system-back.test.cjs';


function backHarness() {
  const source = sharedShell.source();
  const prefix = source.match(/window\.__([a-z]+)BackSend/)?.[1];
  assert.ok(prefix, 'expected the app-specific production Back script');
  const handlers = {};
  const messages = [];
  const clicks = [];
  const entries = [null];
  let position = 0;
  let controls = [];
  let changed = () => {};
  const history = {
    get state() { return entries[position]; },
    pushState(state) {
      entries.splice(position + 1);
      entries.push(state);
      position = entries.length - 1;
    },
    back() {
      if (position > 0) {
        position--;
        handlers.popstate?.();
      }
    },
    forward() {
      if (position + 1 < entries.length) {
        position++;
        handlers.popstate?.();
      }
    },
  };
  class Observer {
    constructor(onChange) { changed = onChange; }
    observe() {}
  }
  const window = { addEventListener: (event, handler) => { handlers[event] = handler; } };
  vm.runInNewContext('(async () => {\n' + source + '\n})()', {
    window,
    history,
    dioxus: { send: (message) => messages.push(message) },
    document: {
      documentElement: {},
      querySelectorAll: (selector) => selector === '[data-back="true"]' ? controls : [],
    },
    MutationObserver: Observer,
    getComputedStyle: () => ({ visibility: 'visible' }),
    queueMicrotask,
    setTimeout,
    clearTimeout,
  });
  return {
    history,
    messages,
    clicks,
    prefix,
    control(name, shown = true) {
      return {
        disabled: false,
        shown,
        getClientRects() { return this.shown ? [{}] : []; },
        closest() { return null; },
        click() {
          clicks.push(name);
          this.shown = false;
          changed();
        },
      };
    },
    controls(next) { controls = next; changed(); },
    changed() { changed(); },
    setScreenBack(value) { window['__' + prefix + 'SetScreenBack'](value); },
    async flush() { await Promise.resolve(); await Promise.resolve(); },
  };
}

test('Android Back unwinds nested sheets in reverse opening order', async () => {
  const h = backHarness();
  const settings = h.control('settings');
  const updates = h.control('updates');
  h.controls([settings, updates]);
  await h.flush();
  assert.equal(h.history.state?.[h.prefix + 'BackTrap'], true);
  h.history.back();
  await h.flush();
  assert.deepEqual(h.clicks, ['updates']);
  assert.equal(h.history.state?.[h.prefix + 'BackTrap'], true);
  h.history.back();
  await h.flush();
  assert.deepEqual(h.clicks, ['updates', 'settings']);
  assert.equal(h.history.state, null, 'no phantom Android history entry');
});

test('closing a sheet by tapping X releases the synthetic Back entry', async () => {
  const h = backHarness();
  const sheet = h.control('sheet');
  h.controls([sheet]);
  await h.flush();
  assert.equal(h.history.state?.[h.prefix + 'BackTrap'], true);
  sheet.shown = false;
  h.changed();
  await h.flush();
  assert.equal(h.history.state, null);
  assert.deepEqual(h.clicks, [], 'closing by X did not issue another Back click');
});

test('Back ignores hidden controls and defers screen steps to the native trail', async () => {
  const h = backHarness();
  const visible = h.control('visible');
  const hidden = h.control('hidden', false);
  h.controls([visible, hidden]);
  await h.flush();
  h.history.back();
  await h.flush();
  assert.deepEqual(h.clicks, ['visible']);
  h.setScreenBack(true);
  await h.flush();
  h.history.back();
  await h.flush();
  assert.equal(h.messages.at(-1), 'back');
  h.setScreenBack(false);
  await h.flush();
  assert.equal(h.history.state, null);
});

function settingsHarness() {
  const handlers = {};
  let mutation = () => {};
  const clicks = [];
  const make = (name) => ({
    name,
    tabIndex: 0,
    disabled: false,
    inert: false,
    isConnected: true,
    getClientRects() { return [{}]; },
    closest() { return null; },
    matches() { return false; },
    focus() { document.activeElement = this; },
  });
  const previous = make('previous');
  const back = make('back');
  back.click = () => clicks.push('back');
  const first = make('first');
  const last = make('last');
  const outside = make('outside');
  const dialog = make('dialog');
  dialog.dataset = {};
  dialog.contains = (node) => [dialog, first, last, back].includes(node);
  dialog.querySelectorAll = (selector) => selector === '[data-back="true"]'
    ? [back]
    : [first, last];
  const body = { children: [dialog, outside], parentElement: null };
  dialog.parentElement = body;
  const document = {
    activeElement: previous,
    body,
    querySelector: (selector) => selector === '.settings-window' ? dialog : null,
    querySelectorAll: () => [dialog],
    addEventListener: (type, handler) => { handlers[type] = handler; },
    removeEventListener: (type) => { delete handlers[type]; },
  };
  class Observer {
    constructor(callback) { mutation = callback; }
    observe() {}
    disconnect() {}
  }
  vm.runInNewContext(sharedShell.asset('settings-dialog.js'), { document, MutationObserver: Observer });
  return {
    document,
    dialog,
    first,
    last,
    back,
    outside,
    previous,
    clicks,
    mutation: () => mutation(),
    press(key, shiftKey = false) {
      const event = {
        key,
        shiftKey,
        prevented: false,
        stopped: false,
        preventDefault() { this.prevented = true; },
        stopImmediatePropagation() { this.stopped = true; },
      };
      handlers.keydown?.(event);
      return event;
    },
  };
}

test('Settings traps Tab, handles Escape and restores inert background', () => {
  const h = settingsHarness();
  assert.equal(h.outside.inert, true, 'underlying screen is inert while Settings is open');
  h.document.activeElement = h.last;
  assert.equal(h.press('Tab').prevented, true);
  assert.equal(h.document.activeElement, h.first);
  assert.equal(h.press('Tab', true).prevented, true);
  assert.equal(h.document.activeElement, h.last);
  const event = h.press('Escape');
  assert.equal(event.prevented, true);
  assert.equal(event.stopped, true);
  assert.deepEqual(h.clicks, ['back']);
  h.dialog.isConnected = false;
  h.mutation();
  assert.equal(h.outside.inert, false);
  assert.equal(h.document.activeElement, h.previous);
});

function hoverHarness() {
  const source = readFileSync(new URL('../assets/hover.js', import.meta.url), 'utf8');
  const handlers = {};
  const timers = new Map();
  let nextTimer = 1;
  let now = 0;
  const node = (parent = null, extra = {}) => ({
    parentElement: parent,
    nodeType: 1,
    dataset: {},
    style: {},
    children: [],
    classList: {
      set: new Set(),
      toggle(name, on) { on ? this.set.add(name) : this.set.delete(name); },
      contains(name) { return this.set.has(name); },
    },
    setAttribute() {},
    appendChild(child) { child.parentElement = this; this.children.push(child); return child; },
    set textContent(_) { this.children = []; },
    contains(other) {
      for (let n = other; n; n = n.parentElement) if (n === this) return true;
      return false;
    },
    closest(selector) {
      for (let n = this; n; n = n.parentElement) if (n.matches?.(selector)) return n;
      return null;
    },
    getBoundingClientRect: () => ({ top: 400, bottom: 420, left: 100, right: 140, width: 40, height: 20 }),
    offsetWidth: 300,
    offsetHeight: 200,
    ...extra,
  });
  const root = node();
  const body = node(root);
  const chip = node(body, {
    matches: (s) => s.includes('[data-inline-hint]') || s.includes('[data-peek]') || s.includes('button'),
  });
  chip.dataset.peek = 'Acute HBV serology\nHBsAg';
  chip.dataset.inlineHint = 'true';
  chip.classList.set.add('inline-ref');
  const outside = node(body);
  const window = {
    innerWidth: 1000,
    innerHeight: 800,
    getSelection: () => ({ isCollapsed: true }),
    addEventListener: (event, handler) => { handlers['window:' + event] = handler; },
  };
  const document = {
    documentElement: root,
    body,
    createElement: () => node(),
    addEventListener: (event, handler) => { handlers[event] = handler; },
  };
  vm.runInNewContext(source, {
    window,
    document,
    Node: { TEXT_NODE: 3 },
    setTimeout: (fn, ms) => { const id = nextTimer++; timers.set(id, { fn, at: now + ms }); return id; },
    clearTimeout: (id) => timers.delete(id),
  });
  const card = body.children.find((c) => c.className === 'peek');
  const fire = (event, fields) => handlers[event]?.({ detail: 1, clientX: 0, clientY: 0, ...fields });
  return {
    card,
    chip,
    outside,
    fire,
    visible: () => window.__stepsHover.visible(),
    advance(ms) {
      now += ms;
      for (const [id, t] of [...timers]) if (t.at <= now) { timers.delete(id); t.fn(); }
    },
    tapChip() {
      fire('pointerdown', { target: chip, pointerType: 'touch' });
      fire('pointerup', { target: chip, pointerType: 'touch' });
      fire('click', { target: chip });
    },
  };
}

test('a citation that names a figure shows its figures above the words', () => {
  const h = hoverHarness();
  h.chip.dataset.peekFigs = JSON.stringify(['data:image/webp;base64,AAA', '<svg viewBox="0 0 1 1"></svg>', 'javascript:x']);
  h.tapChip();
  const kinds = h.card.children.map((c) => c.className);
  assert.deepEqual(kinds, ['peek-img', 'peek-svg ls-fig-svg', 'peek-text'], 'pictures, then drawn figures, then the words');
  assert.equal(h.card.children[0].src, 'data:image/webp;base64,AAA');
  assert.equal(h.card.children[1].innerHTML, '<svg viewBox="0 0 1 1"></svg>');
  h.fire('pointerdown', { target: h.outside, pointerType: 'touch' });
  h.chip.dataset.peekFigs = 'not json';
  h.tapChip();
  assert.equal(h.card.children[0].className, 'peek-text', 'a broken list shows the words alone');
});

test('a book quote stays open while a finger scrolls it, then closes a little after', () => {
  const h = hoverHarness();
  h.tapChip();
  assert.equal(h.visible(), true, 'tapping the page chip opens its quotes');
  const inside = h.card.children[0];
  // Touch the card and start scrolling: the browser cancels the pointer and
  // focus leaves the chip. Neither closes the card.
  h.fire('pointerdown', { target: inside, pointerType: 'touch' });
  h.fire('focusout', { target: h.chip, relatedTarget: null });
  h.fire('pointercancel', { target: inside, pointerType: 'touch' });
  h.fire('scroll', { target: h.card });
  assert.equal(h.visible(), true, 'scrolling inside keeps the card');
  h.advance(1500);
  assert.equal(h.visible(), true, 'still open just after letting go');
  h.fire('pointerdown', { target: inside, pointerType: 'touch' });
  h.advance(10000);
  assert.equal(h.visible(), true, 'a finger resting on the card keeps it open');
  h.fire('pointerup', { target: inside, pointerType: 'touch' });
  h.advance(2000);
  assert.equal(h.visible(), false, 'closes two seconds after the finger lifts');
});

test('a long touch scroll inside the book quote never closes it mid-scroll', () => {
  // Batna issue #1538: the linger used to start at pointercancel,
  // so the card closed under a finger still scrolling it.
  const h = hoverHarness();
  h.tapChip();
  const inside = h.card.children[0];
  h.fire('pointerdown', { target: inside, pointerType: 'touch' });
  h.fire('pointercancel', { target: inside, pointerType: 'touch' });
  for (let i = 0; i < 8; i++) {
    h.advance(1000);
    h.fire('scroll', { target: h.card });
  }
  assert.equal(h.visible(), true, 'eight seconds of scrolling keeps it open');
  h.advance(2000);
  assert.equal(h.visible(), false, 'closes a little after the scrolling stops');
});

test('a mouse wheel inside a pinned book quote never closes it', () => {
  // A mouse wheel used to restart the linger, closing a pinned card two
  // seconds after the last tick with the pointer still on it.
  const h = hoverHarness();
  h.fire('click', { target: h.chip });
  assert.equal(h.visible(), true, 'a click pins the quote');
  for (let i = 0; i < 4; i++) {
    h.fire('scroll', { target: h.card });
    h.advance(1000);
  }
  h.advance(10000);
  assert.equal(h.visible(), true, 'wheel scrolling keeps the pinned card open');
});

test('a tap outside closes the book quote at once', () => {
  const h = hoverHarness();
  h.tapChip();
  h.fire('pointerdown', { target: h.outside, pointerType: 'touch' });
  assert.equal(h.visible(), false);
  h.tapChip();
  h.fire('pointercancel', { target: h.outside, pointerType: 'touch' });
  assert.equal(h.visible(), false, 'a page scroll that starts outside still closes it');
});
