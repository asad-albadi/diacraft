# Scene JSON import evidence

This record concerns original generated inputs and the feature branch. It does not claim production deployment, issue closure or acceptance of the disclosed visual approximations. Supplied exports are not committed, uploaded or used as provenance. The reference application was not taken apart; compatibility assumptions come from public material and our own tests. The files DiaCraft writes are being tested by opening them in the reference app, LibreOffice Draw and draw.io; behavior in those applications remains unverified here.

## Verified behavior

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

The original `diacraft_testkit::scenejson::mixed` recipe contains 20 source elements: two bound nodes, five text elements including Unicode labels, nested and deliberately flattened groups, freehand, two references to one PNG and one JPEG, a frame, an outside member and a crossing arrow. The engine acceptance test asserts 23 foreground shapes including three native groups, 16 foreground roots, five text shapes, three pictures, two Connect rows and one background page. It checks the same counts after a native save/reopen and confirms source bytes are unchanged.

The expected report classes have the `scenejson_` prefix; their suffixes and counts are two `binding_approximated`, three `label_approximated`, four `font_substituted` and one each of `group_flattened`, `frame_clipping_approximated`, `freehand_approximated`, `pressure_approximated`, `fill_approximated` and `sketch_approximated`. Differences are clean sketch geometry, solid patterned fills, native font/line-end metrics, native endpoint/label movement and visible outside-frame contents. Separate tests cover whole-picture crop and picture-opacity approximations.

A Linux release native build passed opening, selection-independent command move/resize/rotate/retext/group move, undo/redo, native save/reopen, PNG/SVG/PDF export, refusal beside an unsaved sentinel, unchanged source hash and zero engine/UI panic counters. The import card and edited drawing were inspected in light and dark native UI. Dark mode used the existing `window.theme` command without preferences enabled.

The changed local WASM build was exercised in Chromium 158.0.8127.88 and Firefox 161.0 on Linux with isolated profiles and built-in fonts, without `CRAFT_FONTS_DIR`. Both passed real file-host drop and chooser import, one approximation card, pointer selection/move/resize, Unicode retext, undo/redo, unsaved-change cancellation, native download/reopen, attached endpoint/label movement after reopen and PNG/SVG/PDF downloads. Malformed input and a 67,108,865-byte input were refused with the edited drawing still visible; a valid empty scene opened a blank page. A zero-byte file was separately refused in Firefox while the drawing remained open. Download signatures and SVG XML were checked, and exported PNGs were inspected. The native downloads were 13,645 bytes in Chromium and 13,489 bytes in Firefox, reflecting different edits. Local storage was empty before and after browser acceptance.

The chooser check uses the browser's file-input path. Chromium's File System Access functions were disabled in its isolated profile to exercise that fallback; the operating-system File System Access picker was not driven. Firefox naturally uses the fallback. Both browser app views remained at the existing default light theme even with Firefox's OS dark preference; dark browser rendering remains unverified, with native dark UI evidence recorded separately. No browser-private app state was used to execute commands.

The preview package is version 0.2.5, built from the working source subsequently committed as `b84783b` plus the final acceptance test and documentation. Its WASM module is 20,829,655 bytes in three parts, under the 21 MiB budget. The build label can show the preceding commit because implementation was uncommitted when compilation started. This is local build evidence, not a deployed commit claim. `cargo xtask web-dpr dist/app` passed all six scenarios, including DPR 1, 1.5, 2 and 3, phone DPR 3 and resizing.

Frame clipping and frame/group coupling are explicitly graded approximations. Maintainer acceptance remains necessary before treating them as closure evidence.

## Final checks

The final reader suite has 94 passing tests, including public-record compatibility, escaped and duplicate consumed fields, exact/later/deleted identity cases, zero-axis paths, preallocation refusal, lowered work/live budgets, deterministic counts and retained-model pricing. Targeted engine scene tests passed 13/13, followed by the additional mixed-scene acceptance test. Earlier connector/connection-point and grouping/lift/label regression sets passed 195 and 68 tests respectively. `cargo +1.95.0 check -p diacraft-scenejson --locked --offline` passed at the declared minimum Rust version. A huge-pixel refusal also passed under a 300,000 KiB virtual-memory child limit.

`cargo xtask fuzz-check` passed all 12 crates and 28 targets. The two new targets were built with nightly-2026-08-21, AddressSanitizer and coverage instrumentation. Each final run exited successfully after 601 seconds with `-max_total_time=600 -timeout=10 -rss_limit_mb=2048 -max_len=4096 -len_control=0`: `scenejson_read` completed 968,741 runs (seed 270027, 480 MiB reported RSS); `scenejson_relationships` completed 19,260 runs (seed 270028, 503 MiB RSS). No crash, hang or timeout artifact was produced. Original generated recipe seeds and mutation corpus stayed outside tracked assets.

`cargo xtask kani` proved 320 harnesses in 18 crates with Kani 0.68.0. All four reader harnesses passed: Base64 allocation bounds, atomic work/live grants, finite bounded coordinate mapping and file-table lookup/comparison charges. No proof was skipped in that full proof run.

`cargo build --workspace --locked`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, the release native build and `cargo xtask site --web` passed. Full `cargo xtask ci` passed all 16 steps with zero skipped steps: 19,890 nextest tests passed (448 excluded/ignored tests skipped), doctests passed, and assets, brands, docs, help, site, dependency policy, licence freshness, parity, layers and WASM Clippy passed. Kani code generation was included; the separate full proof run is recorded above. The final independent branch review follows this implementation gate and is recorded separately below. The earlier interrupted CI attempt had no final result; only the successful complete retry supplies this evidence.

## Production acceptance

The production About view at `https://diacraft.app/` was inspected separately in Chromium on 2026-12-06: version 0.2.5, build `dev-74c1308`. Git confirms that commit is an ancestor without the scene reader crate. No input files were uploaded. A production page is not evidence that the feature branch is deployed. No push, merge or deployment has been performed. The changed-feature production acceptance remains pending an authorized deployment of a containing build; local-preview success must be recorded separately.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-06 | major | Record generated tests, resource/proof/fuzz results, native and browser acceptance, and pending production validation |
