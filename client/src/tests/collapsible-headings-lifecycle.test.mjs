// Tests for controls/observer/event cleanup without a running browser.
// These complement (but do not replace) a TinyMCE integration smoke test.
import test from 'node:test';
import assert from 'node:assert/strict';
import { installCollapsibleHeadings } from '../collapsible-headings.mts';

function fixture() {
  const saved = Object.fromEntries(
    ['HTMLElement', 'MutationObserver', 'window', 'requestAnimationFrame', 'cancelAnimationFrame']
      .map((key) => [key, globalThis[key]]),
  );
  const observers = [];
  const frames = new Map();
  let nextFrameId = 0;
  class FakeElement {
    constructor(doc = null) {
      this.ownerDocument = doc;
      this.children = [];
      this.attributes = new Map();
      this.style = {};
      this.hidden = false;
      this.parent = null;
    }
    setAttribute(key, value) { this.attributes.set(key, value); }
    removeAttribute(key) { this.attributes.delete(key); }
    appendChild(child) {
      child.parent = this;
      this.children.push(child);
      return child;
    }
    replaceChildren(...children) {
      for (const child of this.children) child.parent = null;
      this.children = [];
      for (const child of children) this.appendChild(child);
    }
    remove() {
      if (!this.parent) return;
      this.parent.children.splice(this.parent.children.indexOf(this), 1);
      this.parent = null;
    }
  }
  class Emitter {
    constructor() { this.events = new Map(); }
    on(name, callback) {
      if (!this.events.has(name)) this.events.set(name, new Set());
      this.events.get(name).add(callback);
    }
    off(name, callback) { this.events.get(name)?.delete(callback); }
    addEventListener(name, callback) { this.on(name, callback); }
    removeEventListener(name, callback) { this.off(name, callback); }
    count(name) { return this.events.get(name)?.size ?? 0; }
    emit(name) { for (const callback of [...(this.events.get(name) ?? [])]) callback(); }
  }
  class FakeObserver {
    disconnected = false;
    constructor(callback) { this.callback = callback; observers.push(this); }
    observe() { this.observing = true; }
    disconnect() { this.disconnected = true; }
  }
  const doc = new Emitter();
  doc.head = new FakeElement(doc);
  doc.body = new FakeElement(doc);
  doc.createElement = () => new FakeElement(doc);
  const win = new Emitter();
  win.innerHeight = 1000;
  const root = new FakeElement(doc);
  const editor = new Emitter();
  editor.getElement = () => root;

  globalThis.HTMLElement = FakeElement;
  globalThis.MutationObserver = FakeObserver;
  globalThis.window = win;
  globalThis.requestAnimationFrame = (callback) => {
    const id = ++nextFrameId;
    frames.set(id, callback);
    return id;
  };
  globalThis.cancelAnimationFrame = (id) => frames.delete(id);
  return {
    root, editor, doc, win, observers, frames,
    restore() {
      for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete globalThis[key];
        else globalThis[key] = value;
      }
    },
  };
}

test('removing TinyMCE editor disposes controls, observer and listeners', () => {
  const f = fixture();
  try {
    const dispose = installCollapsibleHeadings(f.editor);
    assert.equal(f.doc.head.children.length, 1);
    assert.equal(f.doc.body.children.length, 1);
    assert.equal(f.editor.count('remove'), 1);
    assert.equal(f.editor.count('SetContent'), 1);
    assert.equal(f.editor.count('input'), 1);
    assert.equal(f.doc.count('scroll'), 1);
    assert.equal(f.win.count('resize'), 1);
    assert.ok(f.root.attributes.has('data-cc-collapse-host'));
    f.editor.emit('remove');
    assert.equal(f.doc.head.children.length, 0);
    assert.equal(f.doc.body.children.length, 0);
    assert.ok(f.observers[0].disconnected);
    assert.equal(f.editor.count('remove'), 0);
    assert.equal(f.editor.count('SetContent'), 0);
    assert.equal(f.editor.count('input'), 0);
    assert.equal(f.doc.count('scroll'), 0);
    assert.equal(f.win.count('resize'), 0);
    assert.ok(!f.root.attributes.has('data-cc-collapse-host'));
    dispose(); // Must be safe even after the remove event.
  } finally { f.restore(); }
});

test('reinstalling for the same editor does not duplicate controls', () => {
  const f = fixture();
  try {
    const first = installCollapsibleHeadings(f.editor);
    const second = installCollapsibleHeadings(f.editor);
    assert.ok(f.observers[0].disconnected);
    assert.equal(f.doc.head.children.length, 1);
    assert.equal(f.doc.body.children.length, 1);
    assert.equal(f.editor.count('remove'), 1);
    assert.equal(f.doc.count('scroll'), 1);
    assert.equal(f.win.count('resize'), 1);
    first(); // An old disposal callback must not break the second installation.
    assert.equal(f.doc.head.children.length, 1);
    second();
    assert.equal(f.doc.head.children.length, 0);
    assert.equal(f.doc.body.children.length, 0);
  } finally { f.restore(); }
});

test('dispose cancels pending mutation-driven refresh frames', () => {
  const f = fixture();
  try {
    installCollapsibleHeadings(f.editor);
    f.editor.emit('input');
    assert.equal(f.frames.size, 1);
    f.editor.emit('remove');
    assert.equal(f.frames.size, 0);
  } finally { f.restore(); }
});
