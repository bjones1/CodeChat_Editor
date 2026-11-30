Project 2 submission
====================

Team name: `<filetoc>` support 1

The specification consists of the section "Filetocs" (with the related
updates to the sections it builds on) in
[server/src/processing/cache-spec.md](server/src/processing/cache-spec.md).

Draft submission
================

Baisangur Yunussov
------------------

GitHub userid: Megabyte135

### Contributions

Wrote the "Filetocs" section of `cache-spec.md`, ran the LLM review rounds on it
and fixed their findings, and set up the team's fork, branch, and this
submission file.

### Build and run test

The first `./bt build` failed because `cargo-nextest` was missing; `./bt
install` then failed on `npm install -g pnpm` (no write access to the system npm
prefix), and succeeded when rerun with `NPM_CONFIG_PREFIX=$HOME/.local`,
installing pnpm, cargo-binstall, cargo-nextest, and the other tools. After that,
`./bt build` completed: it built the Rust server and builder, generated the
TypeScript bindings, bundled the Client with esbuild, and type-checked the
VSCode extension, with only warnings (unused dependencies `test_utils` and
`tracing-subscriber`, one unreachable call). Running the standalone server with
`cargo run -- --port 8765 serve` in `extensions/standalone` started the Actix
webserver, and a request for `/fw/fsb/<repo>/toc.md` returned HTTP 200 with the
rendered page.

### Specification review rounds

(Table showing spec review rounds)

### Last specification review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

(Team member 2 name)
--------------------

GitHub userid: (team member 2's GitHub userid)

### Contributions

(Team member 2's contributions)

### Build and run test

(Summarized LLM output)

### Specification review rounds

(Table showing spec review rounds)

### Last specification review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

(Team member 3 name)
--------------------

(Same sections as Team member 1)

(Team member 4 name)
--------------------

(Same sections as Team member 1)

Final submission
================

Baisangur Yunussov
------------------

GitHub userid: Megabyte135

### Contributions

(Contributions)

### Specification review rounds

(Table showing spec review rounds)

### Last specification review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

### Implementation review rounds

(Table showing implementation review rounds)

### Last implementation review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

(Team member 2 name)
--------------------

(Same sections as Team member 1)

(Team member 3 name)
--------------------

(Same sections as Team member 1)

(Team member 4 name)
--------------------

(Same sections as Team member 1)
