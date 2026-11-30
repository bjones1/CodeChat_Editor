// The CodeChat Editor, a word processor for software developers.<br>Copyright
// (C) 2024-2026 Bryan A. Jones.
//
// This file is part of the CodeChat Editor. The CodeChat Editor is free
// software: you can redistribute it and/or modify it under the terms of the GNU
// General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// The CodeChat Editor is distributed in the hope that it will be useful, but
// WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
// FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more
// details.
//
// You should have received a copy of the GNU General Public License along with
// the CodeChat Editor. If not, see
// [http://www.gnu.org/licenses](http://www.gnu.org/licenses).
//
// `tinymce-config.mts` -- integrate and configure the TinyMCE editor for use
// with the CodeChat Editor
// ==========================================================================
//
// Imports
// -------
//
// See
// [Bundling TinyMCE - Overview](https://www.tiny.cloud/docs/tinymce/latest/bundling-guide/).
//
// Import TinyMCE.
import { default as tinymce, Editor, RawEditorOptions } from "tinymce";
// This is taken from the
// [TinyMCE example code](https://github.com/tinymce/tinymce/blob/main/modules/tinymce/src/core/demo/ts/demo/TinyMceDemo.ts).
// However, esbuild doesn't accept it. This is the workaround:
export { tinymce };

// Default icons are required for TinyMCE 5.3 or above.
import "tinymce/icons/default/index.js";

// A theme is also required.
import "tinymce/themes/silver/index.js";

// Import the skin to use; we're using an inline editor, so load the inline CSS.
import "tinymce/skins/ui/oxide/skin.css";
import "tinymce/skins/ui/oxide/content.inline.css";

// TinyMCE requires a model.
import "tinymce/models/dom/index.js";

// Import plugins.
import "tinymce/plugins/accordion/index.js";
import "tinymce/plugins/advlist/index.js";
import "tinymce/plugins/anchor/index.js";
import "tinymce/plugins/charmap/index.js";
import "tinymce/plugins/directionality/index.js";
// Omit these, since they're large and infrequently used. TODO: dynamically load
// these on first use.
/// import "tinymce/plugins/emoticons/index.js";
/// import "tinymce/plugins/emoticons/js/emojis.js";
/// import "tinymce/plugins/emoticons/js/emojiimages.js";
import "tinymce/plugins/help/index.js";
// TODO: this should be a dynamic import based on the current language.
import "tinymce/plugins/help/js/i18n/keynav/en.js";
import "tinymce/plugins/image/index.js";
import "tinymce/plugins/link/index.js";
import "tinymce/plugins/lists/index.js";
import "tinymce/plugins/media/index.js";
import "tinymce/plugins/quickbars/index.js";
import "tinymce/plugins/searchreplace/index.js";
import "tinymce/plugins/table/index.js";
import "tinymce/plugins/visualblocks/index.js";
import "tinymce/plugins/visualchars/index.js";

// Import premium plugins. NOTE: Download separately and add these to
// `src/plugins`.
/// import './plugins/checklist/plugin';
/// import './plugins/powerpaste/plugin';
/// import './plugins/powerpaste/js/wordimport';

// Import local code.
import { followLink } from "./CodeChatEditor.mjs";
import { keepMathUntypesetInUndo } from "./CodeMirror-integration.mjs";

// Initialization
// --------------
//
// Initialize TinyMCE.
export const init = async (
    // Provide additional editor options; note that the basic setup provided
    // below can't be overridden by these options. The only exception is a value
    // for `setup`, which will be combined with the setup defined in this
    // function.
    additionalOptions: RawEditorOptions,
) => {
    // Merge the provided options with this basic setup, giving priority to the
    // settings below.
    const combinedOptions: RawEditorOptions = Object.assign(
        {},
        additionalOptions,
        {
            // See the list of
            // [plugins](https://www.tiny.cloud/docs/tinymce/latest/plugins/).
            // These must be accompanied by the corresponding import above.
            plugins:
                "accordion advlist anchor charmap directionality help image link lists media quickbars searchreplace table visualblocks visualchars",
            // The imports above apply the skins; don't try to dynamically load
            // the skin's CSS.
            skin: false,
            // Enable the
            // [browser-supplied spellchecker](https://www.tiny.cloud/docs/tinymce/latest/spelling/#browser_spellcheck),
            // since TinyMCE's spellchecker is a premium feature.
            browser_spellcheck: true,
            // Place the TinyMCE menu bar at the top of the screen; otherwise,
            // it floats in front of text, sometimes obscuring what the user
            // wants to edit. See the
            // [docs](https://www.tiny.cloud/docs/tinymce/latest/toolbar-configuration-options/#fixed_toolbar_container).
            fixed_toolbar_container: "#CodeChat-menu",
            // Keep the menu bar in place even when the editor doesn't have
            // focus, so the page doesn't shift when focus changes; instead,
            // <xref ref="cc-7rW8Hk9XWI"></xref> disables it.
            toolbar_persist: true,
            // Use the
            // [inline editing mode](https://www.tiny.cloud/docs/tinymce/latest/use-tinymce-inline/).
            inline: true,
            // Use relative URLs in hyperlinks.
            relative_urls: true,
            // Disable the
            // [TinyMCE toolbar buttons](https://www.tiny.cloud/blog/tinymce-toolbar/)
            // to provide more real estate on the screen.
            toolbar: false,
            // Don't show the file option on the
            // [menu](https://www.tiny.cloud/docs/tinymce/latest/menus-configuration-options/#menubar),
            // which is useless.
            menubar: "edit insert view format table tools help",
            // TinyMCE's default Format menu, from `menu` in
            // `tinymce/themes/silver/theme.js`, with the addition of the
            // <xref ref="cc-5IjYcKOeVG">list menu items</xref>.
            menu: {
                format: {
                    title: "Format",
                    items: `bold italic underline strikethrough superscript subscript codeformat | styles blocks fontfamily fontsize align lineheight | ${BULLET_LIST_ITEM} ${NUMBERED_LIST_ITEM} | forecolor backcolor | language | removeformat`,
                },
            },
            // See
            // [License key](https://www.tiny.cloud/docs/tinymce/latest/license-key).
            license_key: "gpl",
            // Block drag-and-drop of unsupported images and files. See the
            // [docs](https://www.tiny.cloud/docs/tinymce/latest/file-image-upload/#block_unsupported_drop).
            block_unsupported_drop: true,
            // Prevent drag-and-dropping images; this creates a mess. See the
            // [docs](https://www.tiny.cloud/docs/tinymce/latest/copy-and-paste/#paste_data_images).
            paste_data_images: false,
            // TinyMCE's "Get all features" promotional link breaks
            // accessibility. It carries `aria-hidden="true"` yet remains in the
            // tab order, which is the `aria-hidden-focus` failure: a keyboard
            // user lands on a control their screen reader has been told does
            // not exist. Separately, its text fails contrast at 4.31:1
            // (`#086be6` on `#e8f1f8`) against the 4.5:1 requirement. Disable
            // it.
            promotion: false,

            // ### Settings for plugins
            //
            // [Image](https://www.tiny.cloud/docs/tinymce/latest/image/)
            image_caption: true,
            image_advtab: true,
            image_title: true,

            // Quickbar config: disable the insert toolbar (which doesn't seem
            // useful, and also has the image insert, which is problematic
            // currently).
            quickbars_insert_toolbar: false,
            // Put more buttons on the
            // [quick toolbar](https://www.tiny.cloud/docs/tinymce/latest/quickbars/)
            // that appears when text is selected.
            quickbars_selection_toolbar:
                "bold italic underline codeformat | quicklink h2 h3",

            // Needed to allow custom elements.
            extended_valid_elements:
                "graphviz-graph[scale],wc-mermaid,xref[contenteditable|ref],fragment[contenteditable|following|id]",
            // Per the
            // [docs](https://www.tiny.cloud/docs/tinymce/latest/content-filtering/#custom_elements),
            // `~` marks tags as an inline element, not a block element.
            custom_elements: "graphviz-graph,wc-mermaid,~xref,~fragment",

            // Setting the
            // [context menu](https://www.tiny.cloud/docs/tinymce/latest/contextmenu/#contextmenu)
            // replaces TinyMCE's default list, so this must also name the
            // context menus of the plugins imported above, except the link
            // plugin's, which `LINK_MENU` replaces.
            contextmenu: `${LINK_MENU} lists image table`,
        },
    );

    // Merge in additional setup code.
    const oldSetup = combinedOptions.setup;
    combinedOptions.setup = (editor: Editor) => {
        oldSetup?.(editor);
        // Add a "Format as code" button (generated by Gemini).
        editor.ui.registry.addToggleButton("codeformat", {
            text: "<>",
            tooltip: "Format as code",
            onAction: () =>
                editor.execCommand("mceToggleFormat", false, "code"),
            onSetup: (api) => {
                const changed = editor.formatter.formatChanged(
                    "code",
                    (state) => api.setActive(state),
                );
                return () => changed.unbind();
            },
        });
        takeLinkGestures(editor);
        addLinkMenu(editor);
        addListMenuItems(editor);
        disableUiWhenBlurred(editor);
        keepMathUntypesetInUndo(editor);
    };

    // Use these combined options to
    // [init](https://www.tiny.cloud/docs/tinymce/latest/apis/tinymce.root/#init)
    // TinyMCE.
    return await tinymce.init(combinedOptions);
};

// <h2 id="cc-raY86Lp7Yn">Following links</h2>
//
// The Client, rather than TinyMCE's link plugin, follows the links in the
// editor, through `followLink`, so that they act like links everywhere else in
// the Client; see <xref ref="cc-5HePIJjsN2"></xref>. The plugin follows a link
// on Ctrl+click (Cmd+click on macOS) and Alt+Enter through its own private
// code, not through an item the Client could replace, so the handlers below
// take these gestures before the plugin sees them; handlers added during setup
// run before those the plugin adds when the editor initializes. The link
// context menu below likewise replaces the plugin's.
//
// TODO: the "Open link" button of the plugin's quick link form, which the quick
// toolbar's `quicklink` button opens, still follows a link to an id itself,
// searching only the doc block holding TinyMCE. Route it through `followLink`
// when fixing links to an id elsewhere in the current file (see the TODO in
// `followLink`).
const takeLinkGestures = (
    // The editor whose links the Client follows.
    editor: Editor,
) => {
    editor.on("click", (event) => {
        const link =
            event.target instanceof Node
                ? editor.dom.getParent(event.target, isHtmlLink)
                : null;
        if (link !== null && tinymce.util.VK.metaKeyPressed(event)) {
            // The plugin follows a clicked link even when an earlier handler
            // canceled the click, so stop the plugin from seeing it.
            event.preventDefault();
            event.stopImmediatePropagation();
            followLink(link);
        }
    });

    editor.on("keydown", (event) => {
        if (
            event.key === "Enter" &&
            event.altKey &&
            !event.ctrlKey &&
            !event.metaKey &&
            !event.shiftKey
        ) {
            const link = selectedLink(editor);
            if (link !== null) {
                // The plugin ignores a canceled keydown.
                event.preventDefault();
                followLink(link);
            }
        }
    });
};

// Return the link which the keyboard follows, through Alt+Enter or the context
// menu: the link holding the start of the selection, or else the first link in
// the selection. A selected non-editable element encloses its links instead of
// sitting in one, so this is its first link.
const selectedLink = (
    // The editor holding the selection.
    editor: Editor,
    // The link, or `null` if there's none.
): HTMLAnchorElement | null => {
    const range = editor.selection.getRng();
    return (
        editor.dom.getParent(editor.selection.getStart(true), isHtmlLink) ??
        editor.dom
            .select("a[href]", editor.selection.getNode())
            .filter(isHtmlLink)
            .find((link) => range.intersectsNode(link)) ??
        null
    );
};

// Distinguish the HTML links which the Client follows from `a` elements in
// inline SVG, whose `href` isn't a URL. The Server's
// <xref ref="cc-sXGfLxGZDL">sanitizer</xref> removes inline SVG, but only once
// it re-translates an edit which added some; until then, TinyMCE keeps it.
// Mermaid and Graphviz diagrams, which render as SVG, hide theirs in a shadow
// DOM.
const isHtmlLink = (
    // The node to check.
    node: Node,
    // True if `node` is an HTML link with an `href`.
): node is HTMLAnchorElement =>
    node instanceof HTMLAnchorElement && node.hasAttribute("href");

// <h3 id="cc-CEM32HbPfj">The link context menu</h3>
//
// This replaces the link plugin's context menu, whose "Open link" follows a
// link to an id itself, and which offers nothing for non-editable content. The
// Server hydrates cross-references, fragments, gather lists, and math as
// non-editable content; see <xref ref="cc-srNQxJ2znz"></xref>. This menu keeps
// the plugin's items for editing an editable link, and adds its own "Open link"
// for any link. TinyMCE shows its context menus on a long press as well as a
// right click, so this serves touch devices too.
//
// The names under which TinyMCE registers this context menu and its "Open link"
// item.
const LINK_MENU = "codechatlink";
const OPEN_LINK_ITEM = "codechatopenlink";

const addLinkMenu = (
    // The editor whose context menu this is.
    editor: Editor,
) => {
    // The link which the context menu was most recently shown for.
    let menuLink: HTMLAnchorElement | null = null;
    // Whether the keyboard, rather than a pointer, most recently opened the
    // context menu. TinyMCE's theme starts listening for these events only once
    // the editor initializes, so this listener, added during setup, runs first.
    let menuOpenedByKeyboard = false;
    editor.on("contextmenu longpress", (event) => {
        // This repeats `isTriggeredByKeyboard`, private to TinyMCE's theme
        // (`tinymce/themes/silver/theme.js`), which chooses the element passed
        // to `update` below. Browsers aim the keyboard's event at different
        // elements, so its target alone can't tell the keyboard from a pointer.
        menuOpenedByKeyboard =
            event.type !== "longpress" &&
            !("touches" in event) &&
            (event.button !== 2 ||
                (event.target === editor.getBody() &&
                    event.pointerType === ""));
    });

    editor.ui.registry.addContextMenu(LINK_MENU, {
        update: (
            // The element right-clicked or long-pressed, which is the target of
            // the event opening the menu, or the start of the selection when
            // TinyMCE judges that the keyboard opened the menu.
            element,
        ) => {
            menuLink = menuOpenedByKeyboard
                ? selectedLink(editor)
                : // A right click or long press beside a link offers no "Open
                  // link".
                  editor.dom.getParent(element, isHtmlLink);
            // Offer the plugin's
            // [menu items](https://www.tiny.cloud/docs/tinymce/latest/link/#menu-items)
            // for editing a link only in editable content, as the plugin's own
            // menu does.
            if (editor.dom.isEditable(element)) {
                return menuLink === null
                    ? "link"
                    : `link unlink ${OPEN_LINK_ITEM}`;
            }
            return menuLink === null ? "" : OPEN_LINK_ITEM;
        },
    });

    editor.ui.registry.addMenuItem(OPEN_LINK_ITEM, {
        text: "Open link",
        icon: "new-tab",
        onAction: () => {
            // Content the IDE sent while the menu was open may have replaced
            // the link; don't follow a link which is no longer shown.
            if (menuLink !== null && editor.getBody().contains(menuLink)) {
                followLink(menuLink);
            }
        },
    });
};

// <h2 id="cc-5IjYcKOeVG">List menu items</h2>
//
// TinyMCE's
// [docs](https://www.tiny.cloud/docs/tinymce/latest/advlist/#menu-items)
// describe `bullist` and `numlist` menu items in the Format menu, but TinyMCE
// registers these names only as toolbar buttons, which the Client hides. This
// registers them as menu items. TinyMCE initializes its plugins after calling
// `setup`, so a plugin registering its own menu items under these names would
// replace these.
//
// TODO: remove this, and the Format menu in `init`, once TinyMCE provides these
// menu items itself.
const BULLET_LIST_ITEM = "bullist";
const NUMBERED_LIST_ITEM = "numlist";

const addListMenuItems = (
    // The editor whose Format menu holds these items.
    editor: Editor,
) => {
    for (const { name, text, icon, command } of [
        {
            name: BULLET_LIST_ITEM,
            text: "Bullet list",
            icon: "unordered-list",
            command: "InsertUnorderedList",
        },
        {
            name: NUMBERED_LIST_ITEM,
            text: "Numbered list",
            icon: "ordered-list",
            command: "InsertOrderedList",
        },
    ]) {
        editor.ui.registry.addToggleMenuItem(name, {
            text,
            icon,
            onAction: () => editor.execCommand(command),
            // TinyMCE rebuilds a menu's items each time it opens the menu, so
            // this sets an item's state only once.
            onSetup: (api) => {
                api.setActive(editor.queryCommandState(command));
                api.setEnabled(editor.selection.isEditable());
            },
        });
    }
};

// <h2 id="cc-7rW8Hk9XWI">Disabling the menu bar without focus</h2>
//
// `toolbar_persist` stops TinyMCE from hiding its menu bar when the editor loses
// focus. Without that, the menu bar would let the user edit content they can't
// see: in a source file, TinyMCE moves out of a doc block scrolled out of view
// and hides. So this disables the menu bar whenever TinyMCE would have hidden
// it: while `editorManager.focusedEditor` isn't this editor. That's the state
// behind the `focus` and `blur` events which TinyMCE's inline theme uses
// (`render` in `tinymce/themes/silver/theme.js`); it changes only once focus
// leaves both the editor and its own UI, so opening a menu or a dialog doesn't
// disable the menu bar. `editor.hasFocus()` covers only the content area.
//
// Read-only mode is left alone. TinyMCE already disables the items which edit,
// and `editor.ui.setEnabled(true)` does nothing in that mode, so a menu bar
// disabled there would stay disabled once the editor regained focus.
const disableUiWhenBlurred = (
    // The editor whose menu bar this controls.
    editor: Editor,
) => {
    const disableUnlessFocused = () => {
        if (
            editor.editorManager.focusedEditor !== editor &&
            !editor.mode.isReadOnly()
        ) {
            editor.ui.setEnabled(false);
        }
    };
    editor.on("focus", () => {
        editor.ui.setEnabled(true);
        // `setEnabled(true)` enables every control, including those which
        // should stay disabled at the caret; a `NodeChange` restores their
        // state.
        editor.nodeChanged();
    });
    // TinyMCE updates `focusedEditor` only after dispatching `blur`. In design
    // mode, the theme's `init` and `SwitchMode` handlers enable the menu bar,
    // since they set each control's state from its context, such as the
    // editor's mode. They run after this handler, which `setup` registers
    // first. So wait for all of these to finish.
    editor.on("blur init SwitchMode", () =>
        queueMicrotask(disableUnlessFocused),
    );
    // The theme builds the menu bar after `init`, once its skin loads, then
    // fires `NodeChange`. Its handler for that keeps the UI disabled when
    // `editor.ui.isEnabled()` is false, and runs after this one.
    editor.on("NodeChange", disableUnlessFocused);
};
