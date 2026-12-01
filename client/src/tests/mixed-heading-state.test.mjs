
import test from 'node:test';
import assert from 'node:assert/strict';
import { remapMixedCollapsedKeys } from '../mixed-heading-ranges.mts';
const heading = (key, blockFrom, childIndex, label, level = 2, id) => ({ key, blockFrom, childIndex, label, level, id });
const remap = (before, after, keys, change = (pos) => pos) =>
    remapMixedCollapsedKeys(before, after, new Set(keys), change);

test('preserves Section A after inserting source code before its doc block', () => {
    const before = [heading('10:1', 10, 1, 'Section A')];
    const after = [heading('32:1', 32, 1, 'Section A')];
    const mapped = remap(before, after, ['10:1'], (pos) => pos + 22);
    assert.deepEqual([...mapped], ['32:1']);
});

test('preserves a heading in a block at zero when a prefix is inserted', () => {
    const before = [heading('0:3', 0, 3, 'Section A')];
    const after = [heading('0:3', 0, 3, 'Section A')];
    assert.deepEqual([...remap(before, after, ['0:3'], (pos, assoc) => assoc < 0 ? pos : pos + 20)], ['0:3']);
});

test('preserves a heading after doc-block restructuring', () => {
    const before = [heading('0:3', 0, 3, 'Section A')];
    const after = [heading('24:1', 24, 1, 'Section A')];
    assert.deepEqual([...remap(before, after, ['0:3'])], ['24:1']);
});

test('does not transfer a deleted heading state to an unrelated heading', () => {
    const before = [heading('8:1', 8, 1, 'Section A')];
    const after = [heading('20:1', 20, 1, 'Section B')];
    assert.deepEqual([...remap(before, after, ['8:1'])], []);
});

test('uses heading IDs before labels', () => {
    const before = [heading('2:1', 2, 1, 'Old title', 2, 'stable-heading')];
    const after = [heading('8:2', 8, 2, 'New title', 2, 'stable-heading')];
    assert.deepEqual([...remap(before, after, ['2:1'])], ['8:2']);
});

test('keeps two same-named headings separate when positions shift', () => {
    const before = [heading('10:1', 10, 1, 'Overview'), heading('80:1', 80, 1, 'Overview')];
    const after = [heading('15:1', 15, 1, 'Overview'), heading('85:1', 85, 1, 'Overview')];
    assert.deepEqual([...remap(before, after, ['10:1', '80:1'], (pos) => pos + 5)].sort(), ['15:1', '85:1']);
});

test('preserves a renamed heading at the identical mapped block and child index', () => {
    const before = [heading('15:2', 15, 2, 'Old name')];
    const after = [heading('18:2', 18, 2, 'New name')];
    assert.deepEqual([...remap(before, after, ['15:2'], (pos) => pos + 3)], ['18:2']);
});

test('deleted duplicate heading cannot transfer its collapse state to remaining twin', () => {
    const before = [heading('10:1', 10, 1, 'Overview'), heading('80:1', 80, 1, 'Overview')];
    const after = [heading('80:1', 80, 1, 'Overview')];
    assert.deepEqual([...remap(before, after, ['10:1'])], []);
});

test('inserting another equal heading resets ambiguous matching rather than folding a new sibling', () => {
    const before = [heading('10:1', 10, 1, 'Overview'), heading('80:1', 80, 1, 'Overview')];
    const after = [heading('10:1', 10, 1, 'Overview'), heading('45:1', 45, 1, 'Overview'), heading('80:1', 80, 1, 'Overview')];
    assert.deepEqual([...remap(before, after, ['10:1'])], []);
});

test('unchanged duplicate count does not transfer state to a sibling after inserting paragraphs', () => {
    const before = [heading('0:1', 0, 1, 'Overview'), heading('0:3', 0, 3, 'Overview')];
    const after = [heading('0:3', 0, 3, 'Overview'), heading('0:5', 0, 5, 'Overview')];
    assert.deepEqual([...remap(before, after, ['0:3'])], []);
});

test('a unique label takes priority over an old positional address', () => {
    const before = [heading('0:1', 0, 1, 'Section A')];
    const after = [heading('0:1', 0, 1, 'Section X'), heading('0:3', 0, 3, 'Section A')];
    assert.deepEqual([...remap(before, after, ['0:1'])], ['0:3']);
});

test('stable same-block duplicate signatures can retain distinct fold states', () => {
    const before = [heading('0:1', 0, 1, 'Overview'), heading('0:3', 0, 3, 'Overview')];
    const after = [heading('0:1', 0, 1, 'Overview'), heading('0:3', 0, 3, 'Overview')];
    assert.deepEqual([...remap(before, after, ['0:3'])], ['0:3']);
});
