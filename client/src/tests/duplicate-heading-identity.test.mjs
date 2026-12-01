import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import { collectHeadings } from '../collapsible-headings.mts';

const savedHTMLElement = globalThis.HTMLElement;
class Heading {
    constructor(name, text, id = '') {
        this.tagName = name;
        this.textContent = text;
        this.id = id;
    }
    matches(selector) { return selector.split(',').includes(this.tagName.toLowerCase()); }
}
globalThis.HTMLElement = Heading;
after(() => { globalThis.HTMLElement = savedHTMLElement; });

test('identically named headings each receive independent active identities', () => {
        const a = new Heading('H2', 'Overview');
        const b = new Heading('H2', 'Overview');
        const initial = collectHeadings({children: [a, b]}, []);
        assert.equal(initial.length, 2);
        assert.ok(initial.every((entry) => typeof entry.key === 'string' && entry.key.length > 0));
        assert.notEqual(initial[0].key, initial[1].key);
        const reloaded = collectHeadings({children: [a, b]}, initial);
        assert.deepEqual(reloaded.map((entry) => entry.key), initial.map((entry) => entry.key));
    });

    test('editing text of one duplicate preserves its own identity', () => {
        const a = new Heading('H2', 'Overview');
        const b = new Heading('H2', 'Overview');
        const initial = collectHeadings({children: [a, b]}, []);
        a.textContent = 'Introduction';
        const updated = collectHeadings({children: [a, b]}, initial);
        assert.deepEqual(updated.map((entry) => entry.key), initial.map((entry) => entry.key));
    });

    test('recreated identical nodes are not mistakenly assigned the old fold states', () => {
        const initial = collectHeadings({children: [new Heading('H2', 'Overview'), new Heading('H2', 'Overview')]}, []);
        const updated = collectHeadings({children: [new Heading('H2', 'Overview'), new Heading('H2', 'Overview')]}, initial);
        assert.equal(new Set(updated.map((entry) => entry.key)).size, 2);
        assert.ok(updated.every((entry) => !initial.some((old) => old.key === entry.key)));
    });

    test('a unique explicit heading ID survives DOM replacement', () => {
        const initial = collectHeadings({children: [new Heading('H2', 'Overview', 'section-1')]}, []);
        const updated = collectHeadings({children: [new Heading('H2', 'Renamed', 'section-1')]}, initial);
        assert.equal(updated[0].key, initial[0].key);
    });

    test('a unique heading label survives DOM replacement', () => {
        const initial = collectHeadings({children: [new Heading('H3', 'Unique title')]}, []);
        const updated = collectHeadings({children: [new Heading('H3', 'Unique title')]}, initial);
        assert.equal(updated[0].key, initial[0].key);
    });
