// The CodeChat Editor, a word processor for software developers.
// Copyright (C) 2024-2026 Bryan A. Jones, and contributors.
//
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of the CodeChat Editor.

/**
 * Pure section-boundary logic for CodeChat's mixed code/documentation view.
 * All positions are offsets in CodeMirror's (unmodified) document.
 */
export type MixedHeading = {
    key: string;
    level: number;
    blockFrom: number;
    childIndex: number; // one-based direct child index in the HTML doc block
    label?: string; // heading text, used to recognize it after edits
    id?: string; // heading ID, when supplied by the document
};

export type MixedBlock = {
    from: number;
    to: number;
    childCount: number;
};

export type DocHideSlice = {
    blockFrom: number;
    firstChild: number; // one-based, inclusive
    lastChild: number; // one-based, inclusive
};

export type CodeHideSpan = { from: number; to: number };

export type MixedFoldPlan = {
    docSlices: DocHideSlice[];
    codeSpans: CodeHideSpan[];
};

/** A heading owns everything until the next heading of the same or higher rank. */
export function getMixedFoldPlan(
    blocks: readonly MixedBlock[],
    headings: readonly MixedHeading[],
    collapsedKeys: ReadonlySet<string>,
    documentLength: number,
): MixedFoldPlan {
    const docSlices: DocHideSlice[] = [];
    const codeSpans: CodeHideSpan[] = [];
    const blocksByFrom = new Map(blocks.map((block, index) => [block.from, index]));

    for (let i = 0; i < headings.length; ++i) {
        const start = headings[i];
        if (!collapsedKeys.has(start.key)) continue;
        const startIndex = blocksByFrom.get(start.blockFrom);
        if (startIndex === undefined) continue;

        let endHeading: MixedHeading | undefined;
        for (let j = i + 1; j < headings.length; ++j) {
            if (headings[j].level <= start.level) {
                endHeading = headings[j];
                break;
            }
        }
        const endIndex = endHeading
            ? blocksByFrom.get(endHeading.blockFrom)
            : blocks.length - 1;
        if (endIndex === undefined || endIndex < startIndex) continue;

        for (let k = startIndex; k <= endIndex; ++k) {
            const block = blocks[k];
            const firstChild = k === startIndex ? start.childIndex + 1 : 1;
            const lastChild = endHeading && k === endIndex
                ? endHeading.childIndex - 1
                : block.childCount;
            if (firstChild <= lastChild) {
                docSlices.push({ blockFrom: block.from, firstChild, lastChild });
            }
        }
        const from = blocks[startIndex].to;
        const to = endHeading ? blocks[endIndex].from : documentLength;
        if (from < to) codeSpans.push({ from, to });
    }
    return { docSlices, codeSpans };
}

/**
 * Preserve collapsed headings across CodeMirror transactions that shift source
 * positions or rebuild doc blocks. A heading's offset/child index is a
 * presentation address, not a permanent identity.
 *
 * Prefer an explicitly supplied heading ID, then matching heading text and
 * level near the mapped position. As a fallback, an exactly corresponding
 * block and child index can retain state after a heading is renamed. Never
 * assign one old heading to multiple new headings.
 */
export function remapMixedCollapsedKeys(
    before: readonly MixedHeading[],
    after: readonly MixedHeading[],
    collapsedKeys: ReadonlySet<string>,
    mapPosition: (position: number, assoc: -1 | 1) => number,
): Set<string> {
    const result = new Set<string>();
    const claimed = new Set<string>();
    for (const old of before) {
        if (!collapsedKeys.has(old.key)) continue;
        const mappedLeft = mapPosition(old.blockFrom, -1);
        const mappedRight = mapPosition(old.blockFrom, 1);
        const available = after.filter((candidate) =>
            candidate.level === old.level && !claimed.has(candidate.key),
        );
        // IDs may be used only when they uniquely identify one heading on
        // both sides of the transaction. A repeated ID is not an identity.
        const oldIdCount = old.id ? before.filter((h) => h.id === old.id).length : 0;
        const newIdCount = old.id ? after.filter((h) => h.id === old.id).length : 0;
        const byId = old.id && oldIdCount === 1 && newIdCount === 1
            ? available.filter((candidate) => candidate.id === old.id)
            : [];
        const beforeSameLabel = old.label
            ? before.filter((h) => h.label === old.label && h.level === old.level)
            : [];
        const afterSameLabel = old.label
            ? after.filter((h) => h.label === old.label && h.level === old.level)
            : [];
        const labelIsUnique = beforeSameLabel.length === 1 && afterSameLabel.length === 1;
        // If one of several equal headings is deleted/added, the nearest
        // remaining equal heading is NOT necessarily the same heading. In
        // that ambiguous case, deliberately discard the collapsed state.
        const ambiguousDuplicateChange = beforeSameLabel.length > 1 &&
            beforeSameLabel.length !== afterSameLabel.length;
        if (ambiguousDuplicateChange && byId.length === 0) continue;
        const byLabel = labelIsUnique
            ? available.filter((candidate) => candidate.label === old.label)
            : [];
        const byPosition = available.filter((candidate) =>
            (candidate.blockFrom === mappedLeft || candidate.blockFrom === mappedRight) &&
            candidate.childIndex === old.childIndex &&
            // Same-name duplicates should be matched only by their mapped
            // position; don't fall back to an unrelated renamed heading.
            (!old.label || candidate.label === old.label || beforeSameLabel.length === 1),
        );
        const candidates = byId.length > 0 ? byId
            : byPosition.length > 0 ? byPosition : byLabel;
        if (candidates.length === 0) continue;
        const distance = (candidate: MixedHeading) =>
            Math.min(
                Math.abs(candidate.blockFrom - mappedLeft),
                Math.abs(candidate.blockFrom - mappedRight),
            ) * 10 + Math.abs(candidate.childIndex - old.childIndex);
        const selected = [...candidates].sort((a, b) =>
            distance(a) - distance(b) || a.blockFrom - b.blockFrom ||
            a.childIndex - b.childIndex,
        )[0];
        result.add(selected.key);
        claimed.add(selected.key);
    }
    return result;
}
