/**
 * Collapsible headings for doc-only CodeChat documents.
 *
 * UI buttons live OUTSIDE TinyMCE's editable region. Collapsing uses an
 * external stylesheet rather than editing the document's HTML, so the
 * generated controls and hidden state are not serialized with Markdown.
 *
 * NOTE: This implementation deliberately does not fold across CodeMirror
 * code/doc widgets. That requires a separate CodeMirror integration.
 */

interface HeadingEditor {
    getElement(): Element;
    on(name: string, callback: () => void): void;
    off(name: string, callback: () => void): void;
}

type HeadingInfo = {
    element: HTMLElement;
    key: string;
    label: string;
    id: string;
    level: number;
    childIndex: number; // one-based index within its own parent container
    parent: Element;
};

let instanceCounter = 0;
// Only one control layer and set of listeners may be active per TinyMCE editor.
const activeInstallations = new WeakMap<HeadingEditor, () => void>();
const HEADING_SELECTOR = "h1,h2,h3,h4,h5,h6";

const getHeadingLevel = (heading: HTMLElement): number =>
    Number(heading.tagName.substring(1));

let headingKeyCounter = 0;

/**
 * Assign an independent UI identity to every heading (including duplicates).
 * Reuse a key for an unchanged DOM element, an unambiguous explicit ID, or a
 * globally unique label. If duplicate nodes are recreated without an ID, do
 * not guess: reset their fold state rather than transferring it incorrectly.
 * UI keys exist only in memory and are never serialized into source HTML.
 */
export function collectHeadings(root: HTMLElement, previous: readonly HeadingInfo[]): HeadingInfo[] {
    // Markdown headings may occur inside list items and blockquotes, not only
    // directly below the editor root. Retain the parent for local folding.
    const nodes: { element: HTMLElement; parent: Element; childIndex: number }[] = [];
    const visit = (parent: Element) => {
        const children = Array.from(parent.children ?? []);
        children.forEach((child, index) => {
            if (!(child instanceof HTMLElement)) return;
            if (child.matches(HEADING_SELECTOR)) {
                nodes.push({ element: child, parent, childIndex: index + 1 });
            }
            visit(child);
        });
    };
    visit(root);
    const current = nodes.map(({ element, parent, childIndex }) => ({
        element,
        parent,
        label: `${element.tagName}:${element.textContent?.trim().replace(/\s+/g, " ") ?? ""}`,
        id: element.id,
        level: getHeadingLevel(element),
        childIndex,
        key: "",
    }));
    const seenKeys = new Set<string>();
    const count = <T extends { id: string; label: string }>(
        entries: readonly T[], property: "id" | "label", value: string,
    ) => entries.filter((entry) => entry[property] === value).length;

    // Prefer exact element identity. Editing its text or its position must not
    // accidentally transfer state to another heading.
    for (const item of current) {
        const old = previous.find((heading) => heading.element === item.element);
        if (old && !seenKeys.has(old.key)) {
            item.key = old.key;
            seenKeys.add(old.key);
        }
    }
    for (const item of current) {
        if (item.key) continue;
        let candidate: HeadingInfo | undefined;
        if (item.id && count(current, "id", item.id) === 1 &&
            count(previous, "id", item.id) === 1) {
            candidate = previous.find((old) => old.id === item.id && old.level === item.level);
        }
        if (!candidate && count(current, "label", item.label) === 1 &&
            count(previous, "label", item.label) === 1) {
            candidate = previous.find((old) => old.label === item.label);
        }
        if (candidate && !seenKeys.has(candidate.key)) {
            item.key = candidate.key;
            seenKeys.add(candidate.key);
        } else {
            item.key = `heading:${++headingKeyCounter}`;
            seenKeys.add(item.key);
        }
    }
    return current;
}

/** Return the direct-child boundaries covered by a heading (exclusive start). */
export function sectionEnd(
    headings: ReadonlyArray<Pick<HeadingInfo, "level" | "childIndex">>,
    headingIndex: number,
    childCount: number,
): number {
    const current = headings[headingIndex];
    for (let i = headingIndex + 1; i < headings.length; i++) {
        if (headings[i].level <= current.level) return headings[i].childIndex - 1;
    }
    return childCount;
}

/**
 * Attach to an inline TinyMCE instance associated with a doc-only document.
 * Call only after TinyMCE is initialized. No changes are made to source HTML.
 */
export function installCollapsibleHeadings(editor: HeadingEditor): () => void {
    // Reinstallation must not leave the previous observer, listeners, or UI behind.
    activeInstallations.get(editor)?.();
    const root = editor.getElement();
    if (!(root instanceof HTMLElement)) return () => undefined;
    const documentForEditor = root.ownerDocument;
    const instanceId = `cc-collapse-${++instanceCounter}`;
    root.setAttribute("data-cc-collapse-host", instanceId);

    const style = documentForEditor.createElement("style");
    style.setAttribute("data-cc-collapse-ui", instanceId);
    documentForEditor.head.appendChild(style);

    const buttonLayer = documentForEditor.createElement("div");
    buttonLayer.className = "cc-collapse-controls";
    buttonLayer.setAttribute("data-cc-collapse-ui", instanceId);
    Object.assign(buttonLayer.style, {
        position: "fixed",
        left: "0px",
        top: "0px",
        width: "0px",
        height: "0px",
        overflow: "visible",
        pointerEvents: "none",
        zIndex: "5000",
    });
    // Never append generated controls to the TinyMCE editable root.
    documentForEditor.body.appendChild(buttonLayer);

    const collapsed = new Set<string>();
    let headings: HeadingInfo[] = [];
    let buttons: HTMLButtonElement[] = [];
    let destroyed = false;
    let scheduled = false;
    let scheduledFrame: number | undefined;

    const positionButtons = () => {
        if (destroyed) return;
        for (let i = 0; i < headings.length; i++) {
            const rect = headings[i].element.getBoundingClientRect();
            const button = buttons[i];
            if (!button) continue;
            button.style.left = `${Math.max(0, rect.left - 25)}px`;
            button.style.top = `${rect.top + 2}px`;
            // A heading inside a collapsed ancestor has no rendered boxes.
            // Hide its external control rather than leave it at (0, 0) where
            // it would overlap other buttons and remain keyboard-focusable.
            const hasBox = headings[i].element.getClientRects().length > 0;
            button.hidden = !hasBox || rect.bottom < 0 || rect.top > window.innerHeight;
        }
    };

    // Generate a selector for a parent container using its DOM path from
    // the TinyMCE root. No attributes/styles are written to editable descendants,
    // so hiding sections cannot be serialized into document Markdown.
    const pathToParent = (parent: Element): string | undefined => {
        const indices: number[] = [];
        let current: Element | null = parent;
        while (current !== root) {
            const ancestor: Element | null = current.parentElement;
            if (!ancestor) return undefined;
            const index = Array.from(ancestor.children).indexOf(current);
            if (index < 0) return undefined;
            indices.unshift(index + 1);
            current = ancestor;
        }
        return `[data-cc-collapse-host="${instanceId}"]` +
            indices.map((index) => ` > :nth-child(${index})`).join("");
    };

    const applyVisibility = () => {
        const selectors: string[] = [];
        headings.forEach((heading) => {
            if (!collapsed.has(heading.key)) return;
            // A heading inside a blockquote or list item folds only siblings
            // in that container, never paragraphs outside its parent.
            const siblings = headings.filter((other) => other.parent === heading.parent);
            const index = siblings.indexOf(heading);
            const end = sectionEnd(siblings, index, heading.parent.children.length);
            if (end <= heading.childIndex) return;
            const prefix = pathToParent(heading.parent);
            if (!prefix) return;
            const start = heading.childIndex + 1;
            selectors.push(
                `${prefix} > :nth-child(n+${start}):nth-child(-n+${end})`,
            );
        });
        style.textContent = selectors.length
            ? `${selectors.join(",\n")} { display: none !important; }`
            : "";
        headings.forEach((heading, index) => {
            const isCollapsed = collapsed.has(heading.key);
            buttons[index].textContent = isCollapsed ? "▸" : "▾";
            buttons[index].setAttribute("aria-expanded", String(!isCollapsed));
            buttons[index].setAttribute(
                "aria-label",
                `${isCollapsed ? "Expand" : "Collapse"} ${heading.element.textContent?.trim() || "section"}`,
            );
        });
        positionButtons();
    };

    const update = () => {
        if (destroyed) return;
        headings = collectHeadings(root, headings);
        const validKeys = new Set(headings.map((heading) => heading.key));
        for (const key of collapsed) if (!validKeys.has(key)) collapsed.delete(key);
        buttonLayer.replaceChildren();
        buttons = headings.map((heading) => {
            const button = documentForEditor.createElement("button");
            button.type = "button";
            button.className = "cc-collapse-toggle";
            button.style.cssText =
                "position:fixed;pointer-events:auto;border:0;border-radius:3px;" +
                "background:transparent;cursor:pointer;padding:0 4px;" +
                "font:inherit;line-height:1.5;color:inherit;";
            button.addEventListener("mousedown", (event) => event.preventDefault());
            button.addEventListener("click", () => {
                if (collapsed.has(heading.key)) collapsed.delete(heading.key);
                else collapsed.add(heading.key);
                applyVisibility();
            });
            buttonLayer.appendChild(button);
            return button;
        });
        applyVisibility();
    };

    const scheduleUpdate = () => {
        if (destroyed || scheduled) return;
        scheduled = true;
        scheduledFrame = requestAnimationFrame(() => {
            scheduledFrame = undefined;
            scheduled = false;
            update();
        });
    };

    const observer = new MutationObserver(scheduleUpdate);
    observer.observe(root, { childList: true, subtree: true, characterData: true });
    documentForEditor.addEventListener("scroll", positionButtons, true);
    window.addEventListener("resize", positionButtons);
    editor.on("SetContent", scheduleUpdate);
    editor.on("input", scheduleUpdate);

    // TinyMCE fires "remove" when an editor is disposed. Dispose the outside
    // controls before the editor's DOM can be detached or replaced.
    const onRemove = () => dispose();
    const dispose = () => {
        if (destroyed) return;
        destroyed = true;
        if (scheduledFrame !== undefined) cancelAnimationFrame(scheduledFrame);
        scheduledFrame = undefined;
        scheduled = false;
        observer.disconnect();
        documentForEditor.removeEventListener("scroll", positionButtons, true);
        window.removeEventListener("resize", positionButtons);
        editor.off("SetContent", scheduleUpdate);
        editor.off("input", scheduleUpdate);
        editor.off("remove", onRemove);
        buttonLayer.remove();
        style.remove();
        root.removeAttribute("data-cc-collapse-host");
        if (activeInstallations.get(editor) === dispose) {
            activeInstallations.delete(editor);
        }
    };
    editor.on("remove", onRemove);
    activeInstallations.set(editor, dispose);
    update();
    return dispose;
}
