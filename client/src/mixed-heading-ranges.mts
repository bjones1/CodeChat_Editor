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
