// Tests for the pure section-boundary algorithm used by the
// Collapsing headings 2 prototype. These do not replace browser UI tests.
import test from 'node:test';
import assert from 'node:assert/strict';
import { sectionEnd } from '../collapsible-headings.mts';

// childIndex is 1-based and refers to a direct child of the editor root.
test('h2 section stops immediately before the next h2', () => {
  const headings = [{ level: 2, childIndex: 1 }, { level: 2, childIndex: 5 }];
  assert.equal(sectionEnd(headings, 0, 7), 4);
});

test('h2 section includes nested h3 and h4 headings', () => {
  const headings = [
    { level: 2, childIndex: 1 },
    { level: 3, childIndex: 3 },
    { level: 4, childIndex: 5 },
    { level: 2, childIndex: 8 },
  ];
  assert.equal(sectionEnd(headings, 0, 10), 7);
});

test('section ends before a higher-level heading', () => {
  const headings = [
    { level: 3, childIndex: 2 },
    { level: 2, childIndex: 6 },
  ];
  assert.equal(sectionEnd(headings, 0, 9), 5);
});

test('last heading section continues through the end of the document', () => {
  assert.equal(sectionEnd([{ level: 1, childIndex: 2 }], 0, 12), 12);
});

test('empty section ends at its own heading', () => {
  const headings = [
    { level: 2, childIndex: 3 },
    { level: 2, childIndex: 4 },
  ];
  assert.equal(sectionEnd(headings, 0, 8), 3);
});

test('nested h3 section stops at another h3 within the same h2', () => {
  const headings = [
    { level: 2, childIndex: 1 },
    { level: 3, childIndex: 3 },
    { level: 3, childIndex: 6 },
    { level: 2, childIndex: 10 },
  ];
  assert.equal(sectionEnd(headings, 1, 12), 5);
});
