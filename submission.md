# Project 2 submission — Collapsing headings 2

## Team

- Gazizuly Yerassyl (`egazizuly`, e_gazizuly@kbtu.kz)
- Koshkinbayeva Aidana (ai_koshkinbayeva@kbtu.kz)
- Kuanyshbekov Madi (ma_kuanyshbekov@kbtu.kz)
- Shyngysuly Sanzhar (s_shyngysuly@kbtu.kz)

Specification: `docs/design.md`, under **Requirements → Collapsible headings**.

## Draft submission

### Contributions

- **Gazizuly Yerassyl:** Drafted the collapsible-headings specification and revised it in response to three LLM-assisted specification-review rounds. Defined heading boundaries, controls, nested sections, code/doc-block visibility, keyboard accessibility, document updates, and verification scenarios. GitHub commit identifiers: **[fill in from GitHub history]**.
- **Koshkinbayeva Aidana:** **[Add only work actually completed, plus commit ID.]**
- **Kuanyshbekov Madi:** **[Add only work actually completed, plus commit ID.]**
- **Shyngysuly Sanzhar:** **[Add only work actually completed, plus commit ID.]**

### Compiler / build-and-run test

**Status: Not yet verified.** No successful local build or application test has been demonstrated in the review conversation. Do not describe the application as compiled or tested until this is executed and its output recorded.

Documented build instructions from `docs/design.md`:

1. Install Rust and Node.js/npm.
2. From the repository root, run `./bt install` and `./bt build` (in a shell supporting `./bt`).
3. From `server/`, run `cargo run -- start ../README.md`.

**[After running these commands, record environment, exact commands, stdout/stderr summary, outcome, and any required setup.]**

### Specification review rounds

| Round | Findings | Main changes made |
| --- | ---: | --- |
| 1 | 5 | Added Markdown-parser heading recognition, initially expanded headings, empty-section behavior, state after document updates, and accessible keyboard operation. |
| 2 | 3 | Aligned the Vision text with section boundaries (`same or higher level`); clarified state preservation without prescribing a new identity mechanism; specified behavior when collapsing empty sections. |
| 3 | 1 low-severity | Detected redundant wording in Document updates. Recommended consolidating the duplicated state-preservation rule. **Confirm that this edit was committed before claiming it was made.** |

### Last specification review

**LLM:** ChatGPT GPT-6.

**Review prompt (faithful record of the final review objective):**

> Review the revised `Collapsible headings` requirements in `docs/design.md` after the second review round. Check whether the three previous issues were addressed: conflicting Vision/Requirements section boundaries, ambiguous state preservation, and empty-section behavior. Identify remaining substantive contradictions or redundant requirements. Keep the review limited to this specification and report findings by severity.

**Review result (summarized):**

- The Vision sentence now correctly states that a section extends to the next heading of the same or a higher level.
- Empty-section collapse and expansion behavior is now explicit.
- Heading state preservation is described without requiring a new identification system.
- **Low severity (1):** Document updates repeats the rule about preserving heading state. Consolidate the two sentences. No other substantive issues were reported in that limited review.

**Recommended replacement for the Document updates subsection:**

> When a document is edited, the displayed heading structure and the boundaries of collapsible sections shall reflect the updated document. Collapsing and expanding shall not alter the Markdown source.
>
> A heading's expanded or collapsed state shall be preserved when the editor can associate the heading before and after an edit using its existing document identity information. If the heading cannot be matched unambiguously, its state shall default to expanded. This requirement does not prescribe a new heading identification mechanism.

## Final submission (to complete after implementation)

### Contributions

**[Add the actual implementation/testing contributions and individual commit IDs for all four team members.]**

### Specification review rounds

**[Update with additional post-feedback reviews, if any; do not invent rounds.]**

### Last specification review

**[Insert the most recent actual LLM, exact prompt, and review output after the final specification changes.]**

### Implementation review rounds

**Not started.** Implementation of collapsible headings has not yet been demonstrated or reviewed.

### Last implementation review

**Not started.** Add the LLM identity, exact prompt, and review output only after implementation and tests exist.
