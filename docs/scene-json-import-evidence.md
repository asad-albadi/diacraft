# Scene JSON import evidence

This record concerns original generated inputs and the feature branch. It does not claim production deployment, issue closure or acceptance of the disclosed visual approximations. Supplied exports are not committed, uploaded or used as provenance. The reference application was not taken apart; compatibility assumptions come from public material and our own tests. The files DiaCraft writes are being tested by opening them in the reference app, LibreOffice Draw and draw.io; behavior in those applications remains unverified here.

## Implemented behavior checked so far

| Area | Evidence |
|---|---|
| Recognition and admission | Reader tests cover scene/clipboard envelopes, property order, damaged recognized input, duplicate identities, unsupported versions and lowered budgets |
| Native geometry and text | Original rectangles, ellipses, diamonds, Unicode text, style cells, native resize formulas and evaluator stability |
| Opening lifecycle | Engine tests: clean imported document, no source baseline, Save As, source bytes unchanged, refusal preserves previous snapshot/history |
| CLI and MCP | Direct export/conversion and the shared import-report DTO; old result fields and draw.io behavior retained |
| Grouping | Nested group pose, move/undo/redo/native reopen/ungroup, interleaved flattening and cyclic/conflicting membership |
| Paths and bindings | Later/exact target resolution, both public binding record forms, native Connect rows, unsupported/deleted/degenerate target refusal, preserved initial waypoints, cross-group frames |
| Editing attached ends | Native target move/rotate/resize/group/undo/redo/save/reopen; endpoint matches native connection-point geometry |
| Labels | One editable text peer, owner resolution, stale reverse references, conflicting-owner refusal, route travel/closest tie/offset, native retext/move/group/undo/reopen |
| Freehand | Editable vector geometry, closed polygon fill, native resize/save/reopen, pressure notes, 20,000-point acceptance and 20,001-point refusal |
| Pictures | Original generated PNG and handwritten minimal JPEG; 2,000 references share one Arc; native/VSDX/ODG bytes survive reopen; exported central pixels match the original colour |
| Pixel refusal | A tiny payload claiming 100,000 × 100,000 pixels is refused before a pixel-buffer charge/allocation, with reader peak under 1 MB |
| Arithmetic proof | Kani 0.68.0, `cargo kani -p diacraft-scenejson --harness base64_allocation_bound_never_wraps`: one harness, all 47 checks successful |
| Picture sharing memory | Linux child-process resource accounting: 2,000 references peak at 45,104 KiB RSS; no nextest heavy-test exception needed |

Frame tests and isolated Chromium/Firefox screenshots verify a named boundary, an outside teal child, an unclipped crossing red arrow, the stored page colour and one import card. The changed WASM module was 20,822,066 bytes in three parts. Targeted engine/UI scene tests after these changes: 18 passed. Reader tests after frame implementation: 71 passed. Targeted engine results before frame changes: 11 passed, including image writers and pixel export; prior group/lift/route-label regressions: 68 passed; connector/connection-point regressions: 195 passed. Final branch checks below supersede these intermediate counts.

## Runtime evidence before the complete feature

A Task 6 release native build opened an original basic scene through the loopback control channel, displayed one import card, refused a plain Save and wrote a native Save As without changing the source hash. Its screenshot was inspected. Chromium 158.0.8127.88 and Firefox 161.0 opened the same original scene through real browser file-host drop events in a changed local WASM build; both screenshots were inspected. These were basic opening checks, not acceptance of later relationships/media/frames.

Native scripts use `DIACRAFT_NO_PREFS=1`, `DIACRAFT_NO_SPLASH=1` and explicitly scoped automation roots. Browser sessions use temporary isolated profiles. Screenshots and generated files remain scratch artifacts rather than published assets.

## Complete-scene acceptance

The final generated mixed scene must include two bound nodes, Unicode labels, nested and deliberately flattened groups, editable freehand, reused PNG/JPEG media, a frame and a crossing arrow. Expected differences are clean sketch geometry, solid patterned fills, native font/line-end metrics, native endpoint/label movement, whole-picture crop fallback, separate picture-opacity approximation, visible outside frame contents and a native frame-name text block.

Frame clipping and frame/group coupling are explicitly graded approximations. Maintainer acceptance remains necessary before treating them as closure evidence.

## Final checks

Final compatibility/property/resource tests, ten-minute fuzz runs, full proofs/gates, current native and browser acceptance and final independent review are pending while implementation continues. Their actual commands and results will replace this paragraph before completion.

## Production acceptance

The production root at `https://diacraft.app/` was fetched separately during implementation. A production page is not evidence that the feature branch is deployed. No push, merge or deployment has been performed. The changed-feature production acceptance remains pending an authorized deployment of a containing build; local-preview success must be recorded separately.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-06 | major | Start an evidence record from generated tests and isolated runtime checks |
