import test from 'node:test';
import assert from 'node:assert/strict';
import { getMixedFoldPlan } from '../mixed-heading-ranges.mts';

const blocks = [
    { from: 0, to: 8, childCount: 4 },  // Title, intro, Section A, description
    { from: 15, to: 21, childCount: 2 }, // Nested section + paragraph
    { from: 28, to: 35, childCount: 2 }, // Section B + paragraph
    { from: 42, to: 49, childCount: 2 }, // Final Section + paragraph
];
const headings = [
    { key: 'h1', level: 1, blockFrom: 0, childIndex: 1 },
    { key: 'a', level: 2, blockFrom: 0, childIndex: 3 },
    { key: 'nested', level: 3, blockFrom: 15, childIndex: 1 },
    { key: 'b', level: 2, blockFrom: 28, childIndex: 1 },
    { key: 'final', level: 1, blockFrom: 42, childIndex: 1 },
];
const plan = (keys) => getMixedFoldPlan(blocks, headings, new Set(keys), 60);

test('Section A hides its paragraph, nested doc block and code before B', () => {
    assert.deepEqual(plan(['a']), {
        docSlices: [
            { blockFrom: 0, firstChild: 4, lastChild: 4 },
            { blockFrom: 15, firstChild: 1, lastChild: 2 },
        ],
        codeSpans: [{ from: 8, to: 28 }],
    });
});

test('Nested subsection stops at next h2', () => {
    assert.deepEqual(plan(['nested']), {
        docSlices: [{ blockFrom: 15, firstChild: 2, lastChild: 2 }],
        codeSpans: [{ from: 21, to: 28 }],
    });
});

test('Section B stops before Final Section', () => {
    assert.deepEqual(plan(['b']), {
        docSlices: [{ blockFrom: 28, firstChild: 2, lastChild: 2 }],
        codeSpans: [{ from: 35, to: 42 }],
    });
});

test('Last heading continues through end of source', () => {
    assert.deepEqual(plan(['final']), {
        docSlices: [{ blockFrom: 42, firstChild: 2, lastChild: 2 }],
        codeSpans: [{ from: 49, to: 60 }],
    });
});

test('Multiple collapsed sections preserve their independent boundaries', () => {
    assert.deepEqual(plan(['nested', 'b']).docSlices, [
        { blockFrom: 15, firstChild: 2, lastChild: 2 },
        { blockFrom: 28, firstChild: 2, lastChild: 2 },
    ]);
});

test('No folds means no hidden source', () => {
    assert.deepEqual(plan([]), { docSlices: [], codeSpans: [] });
});
