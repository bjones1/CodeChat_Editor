// Regression tests for CodeRabbit comments on nested Markdown headings and
// external control visibility. These validate our DOM-selection logic; the
// real TinyMCE renderer still needs an interactive browser smoke test.
import test from 'node:test';
import assert from 'node:assert/strict';
import { collectHeadings, installCollapsibleHeadings } from '../collapsible-headings.mts';

const originals = Object.fromEntries(
  ['HTMLElement', 'MutationObserver', 'window', 'requestAnimationFrame', 'cancelAnimationFrame']
    .map((key) => [key, globalThis[key]]),
);

function fixture() {
  const listeners = new Map();
  const makeEmitter = (obj) => {
    obj.addEventListener = (name, fn) => {
      if (!listeners.has(obj)) listeners.set(obj, new Map());
      const map = listeners.get(obj);
      if (!map.has(name)) map.set(name, new Set());
      map.get(name).add(fn);
    };
    obj.removeEventListener = (name, fn) => listeners.get(obj)?.get(name)?.delete(fn);
    obj.emit = (name) => {
      for (const fn of listeners.get(obj)?.get(name) ?? []) fn();
    };
    return obj;
  };
  class FakeElement {
    constructor(tagName, doc, text = '') {
      this.tagName = tagName.toUpperCase();
      this.ownerDocument = doc;
      this.textContent = text;
      this.id = '';
      this.children = [];
      this.parentElement = null;
      this.style = {};
      this.hidden = false;
      this.rendered = true;
      this.attributes = new Map();
      makeEmitter(this);
    }
    matches(selector) { return selector.toUpperCase().split(',').includes(this.tagName); }
    setAttribute(name, value) { this.attributes.set(name, value); }
    removeAttribute(name) { this.attributes.delete(name); }
    appendChild(child) { child.parentElement = this; this.children.push(child); return child; }
    replaceChildren(...children) {
      this.children.forEach((c) => { c.parentElement = null; });
      this.children = [];
      children.forEach((c) => this.appendChild(c));
    }
    remove() {
      if (!this.parentElement) return;
      const siblings = this.parentElement.children;
      siblings.splice(siblings.indexOf(this), 1);
      this.parentElement = null;
    }
    getBoundingClientRect() {
      return this.rendered
        ? { left: 60, top: 20, bottom: 40, height: 20 }
        : { left: 0, top: 0, bottom: 0, height: 0 };
    }
    getClientRects() { return this.rendered ? [this.getBoundingClientRect()] : []; }
  }
  const doc = makeEmitter({});
  doc.createElement = (name) => new FakeElement(name, doc);
  doc.head = doc.createElement('head');
  doc.body = doc.createElement('body');
  const win = makeEmitter({ innerHeight: 900 });
  const root = doc.createElement('div');
  const editor = { getElement: () => root, ...makeEmitter({}) };
  editor.on = editor.addEventListener;
  editor.off = editor.removeEventListener;
  globalThis.HTMLElement = FakeElement;
  globalThis.MutationObserver = class {
    observe() {}
    disconnect() {}
  };
  globalThis.window = win;
  globalThis.requestAnimationFrame = (fn) => { fn(); return 1; };
  globalThis.cancelAnimationFrame = () => {};
  return {
    root, doc, editor, win,
    element(name, text = '') { return new FakeElement(name, doc, text); },
    restore() {
      for (const [key, value] of Object.entries(originals)) {
        if (value === undefined) delete globalThis[key];
        else globalThis[key] = value;
      }
    },
  };
}

test('finds headings nested in blockquotes and list items', () => {
  const f = fixture();
  try {
    const quote = f.root.appendChild(f.element('blockquote'));
    const quoted = quote.appendChild(f.element('h2', 'Quoted'));
    quote.appendChild(f.element('p', 'Inside'));
    const list = f.root.appendChild(f.element('ul'));
    const item = list.appendChild(f.element('li'));
    const listed = item.appendChild(f.element('h3', 'Listed'));
    const headings = collectHeadings(f.root, []);
    assert.deepEqual(headings.map((h) => h.element), [quoted, listed]);
    assert.deepEqual(headings.map((h) => h.childIndex), [1, 1]);
    assert.deepEqual(headings.map((h) => h.parent), [quote, item]);
  } finally { f.restore(); }
});

test('folding quoted heading hides only within the quote, not outside content', () => {
  const f = fixture();
  try {
    const quote = f.root.appendChild(f.element('blockquote'));
    quote.appendChild(f.element('h2', 'Quoted'));
    quote.appendChild(f.element('p', 'Inside'));
    f.root.appendChild(f.element('p', 'Outside'));
    const dispose = installCollapsibleHeadings(f.editor);
    const button = f.doc.body.children[0].children[0];
    button.emit('click');
    const css = f.doc.head.children[0].textContent;
    assert.match(css, /nth-child\(1\) > :nth-child\(n\+2\):nth-child\(-n\+2\)/);
    assert.doesNotMatch(css, /\[data-cc-collapse-host="[^"]+"\] > :nth-child\(n\+2\)/);
    dispose();
  } finally { f.restore(); }
});

test('external buttons are hidden when their heading has no rendered rectangle', () => {
  const f = fixture();
  try {
    const outer = f.root.appendChild(f.element('h2', 'Parent'));
    const quote = f.root.appendChild(f.element('blockquote'));
    const nested = quote.appendChild(f.element('h3', 'Child'));
    quote.appendChild(f.element('p', 'Nested details'));
    const dispose = installCollapsibleHeadings(f.editor);
    assert.equal(f.doc.body.children[0].children.length, 2);
    nested.rendered = false; // Simulate CSS display:none on the parent container.
    f.doc.emit('scroll');
    assert.equal(f.doc.body.children[0].children[1].hidden, true);
    assert.equal(f.doc.body.children[0].children[0].hidden, false);
    dispose();
  } finally { f.restore(); }
});
