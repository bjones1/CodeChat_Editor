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
    key: string | null;
    level: number;
    childIndex: number;
};

let instanceCounter = 0;
// Only one control layer and set of listeners may be active per TinyMCE editor.
const activeInstallations = new WeakMap<HeadingEditor, () => void>();
const HEADING_SELECTOR = "h1,h2,h3,h4,h5,h6";

const getHeadingLevel = (heading: HTMLElement): number =>
    Number(heading.tagName.substring(1));

function collectHeadings(root: HTMLElement): HeadingInfo[] {
    const elements = Array.from(root.children);
    const headings = elements.filter(
        (element): element is HTMLElement =>
            element instanceof HTMLElement && element.matches(HEADING_SELECTOR),
    );
    const labels = headings.map(
        (heading) =>
            `${heading.tagName}:${heading.textContent?.trim().replace(/\s+/g, " ") ?? ""}`,
    );
    const counts = new Map<string, number>();
    for (const label of labels) counts.set(label, (counts.get(label) ?? 0) + 1);

    return headings.map((element, index) => {
        const label = labels[index];
        // Repeated identical headings cannot be matched unambiguously after an edit.
        const key = element.id
            ? `id:${element.id}`
            : counts.get(label) === 1
              ? `label:${label}`
              : null;
        return {
            element,
            key,
            level: getHeadingLevel(element),
            childIndex: elements.indexOf(element) + 1,
        };
    });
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
            button.hidden = rect.bottom < 0 || rect.top > window.innerHeight;
        }
    };

    const applyVisibility = () => {
        const directChildCount = root.children.length;
        const selectors: string[] = [];
        headings.forEach((heading, index) => {
            if (heading.key === null || !collapsed.has(heading.key)) return;
            const end = sectionEnd(headings, index, directChildCount);
            if (end <= heading.childIndex) return;
            const start = heading.childIndex + 1;
            selectors.push(
                `[data-cc-collapse-host="${instanceId}"] > :nth-child(n+${start}):nth-child(-n+${end})`,
            );
        });
        style.textContent = selectors.length
            ? `${selectors.join(",\n")} { display: none !important; }`
            : "";
        headings.forEach((heading, index) => {
            const isCollapsed = heading.key !== null && collapsed.has(heading.key);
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
        headings = collectHeadings(root);
        buttonLayer.replaceChildren();
        buttons = headings.map((heading) => {
            const button = documentForEditor.createElement("button");
            button.type = "button";
            button.className = "cc-collapse-toggle";
            button.style.cssText =
                "position:fixed;pointer-events:auto;border:0;border-radius:3px;" +
                "background:transparent;cursor:pointer;padding:0 4px;" +
                "font:inherit;line-height:1.5;color:inherit;";
            button.disabled = heading.key === null;
            button.addEventListener("mousedown", (event) => event.preventDefault());
            button.addEventListener("click", () => {
                if (heading.key === null) return;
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
