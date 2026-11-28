# ADR-0226: Memory of the grid build

Status: Accepted. Amends ADR-0223 (its Context line 43 and its section "Measured numbers"). Amends ADR-0225 (its Context line 16, line 24, and items (r) and (t)). Amends ADR-0222 (its Context line 20, lines 124 to 125, line 127, and line 208)
Date: 2026-11-28
Deciders: project owner

## Context

The terms of this ADR:

- MiB is 1 048 576 bytes. MB is 1 000 000 bytes. B is bytes. M is 1 000 000 bytes.
- A grid answer, the row model, the HTML, an array level, and a type level have the meaning of ADR-0223.
- A phase is a part of a render interval between two heap marks.
- "Measured" means a value of a log of the attribution memo of 2026-11-27. "Estimate" means a sum of measured sites, not a run.
- The three profiled answers are the `GET` page `en`, the read-only page `pl`, and the refused round 1 page `en`.
- `cdca4d2` is the commit of `main` before the change `grid-build-memory`.

The facts of ADR-0223 at the base of this change:

- ADR-0223 (t) pins the length, the SHA-256, and the peak heap of each grid answer of the largest valid parameter of A26.
- ADR-0225 (t) adds two pins at the cap of a bound text.
- ADR-0223 Context line 43 estimates the row model at about the size of the HTML.

The attribution memo measured each render interval with `dhat` and heap marks. Its logs are outside the repository. The findings at `cdca4d2`:

- At the peaks of the three profiled answers, the row model holds 0 B.
- The built grid of the `GET` holds 31 574 502 B. The HTML of the same answer holds 22 569 867 B. The grid is thus larger than the HTML.
- The `GET` inputs hold 24 987 808 B before `grid_of`.
- `LimitSet::new` builds one string for each prefix of each limit path. This set holds most of the build peak.
  - The build of the `GET` peaks at 106 201 040 B. The build of the refused round 1 page peaks at 173 268 309 B.
- A refused form holds the leaf texts and the limit list while it builds the grid. The leaf texts alone hold 40 297 344 B.

The change `limit-text-cap` moved the other memory decisions to a later change (ADR-0225 (p) and (r)). This ADR is the first part of that work. It makes the build of the grid smaller. It adds no budget and no write check.

## Decision drivers

- The peak of each grid answer of the largest valid parameter falls. The HTML stays byte for byte the same (ADR-0223 (q)).
- The forms keep their behavior. A form lists every bad field at once (ADR-0041). A changed form body gets one line (ADR-0138).
- The lookup of the line under each input stays (ADR-0039 (n)). The inputs of a closed group stay in the form (ADR-0039 (l)).
- A pin never rises. Round 1 of the value leg stays a report without a gate (ADR-0225 (n)).
- The later change plans the budget `form.grid_memory`, the write check with `E-WEB-018`, A54, and the bound on parallel `GET` pages. It starts from the new peaks.
- Each numeric setting comes from `reliability.md` §7.11. This ADR adds no setting.

## Considered options

- Do nothing, and plan the budget on the peaks of `cdca4d2`. The budget then covers a build that wastes most of its memory.
- Box only the mode row, and map each path to a row number. The memo used this variant. It gives about 9 M for the held grid. This ADR keeps a `LeafIds` value for each path, so the ids and the order of the fault lines stay (item (g)).
- Keep the set `index_levels` and shrink its strings. The set stays a copy of the limit paths, so it keeps a part of the cost. Item (b) drops it.
- Exclude C2e and let task 4.1 record a missed refused target. The owner accepted C2e on 2026-11-28 (item (h)).

## Decision

### Scope and targets

- (a) This ADR records seven parts of the change `grid-build-memory`: C1, C2a, C2b, C2c, C2d, C2e, and C3a. Each part keeps the HTML byte for byte.
  - The `GET` target is a render peak of at most 49 653 707 B. It applies to `largest_page_en`, `largest_page_pl`, and `largest_page_fragment_pl`.
  - The refused target is a render peak of at most 60 959 672 B. It applies to the four answers of refused round 1.
  - The targets are no CI gate. Task 4.1 compares the raw measured peak of each variant with its target, without `PEAK_SLACK`, and records the result in this ADR.
  - The `GET` target applies to the three pages only. The tests pin the other answers, and each pin never rises.

### The parts

- (b) C1: `LimitSet` drops the field `index_levels`. `has_index_at` asks the sorted `rows` for the first key at or after `<prefix>[+`.
  - The query returns true when that key starts with `<prefix>`, then an index segment. An index segment starts with `-` or a digit.
  - Both characters sort after `*` and `+`, so the query skips the keys of `[*]`. It is one `BTreeMap::range` lookup and no scan.
  - `LimitSet::new` keys each row by the `Display` text of a parsed path, so each key is canonical. The query relies on this rule.
  - `each_type_levels` inserts each type level into its set at once. `mixed_type_levels` inserts the `[*]` type levels one at a time. Neither buffers a `Vec`.
  - Gain, measured: the `GET` build falls from 106 201 040 B to 72 040 843 B. The refused build falls from 173 268 309 B to 126 708 733 B.
  - The gain of `mixed_type_levels` on the fixture is 0 B (estimate). No profile shows that site.
- (c) C2a: the refused save drops its texts before it builds the refused form.
  - `ready` calls one sync refusal step of `prepare.rs`. The step takes `value` and `limits` by value.
  - The step keeps `limits.is_err()` in a local flag. Then it drops both values and calls `refuse_checked` with the flag.
  - `refuse_checked` reads only the flag. It builds the lines of the bad limit rows again, so the summary keeps its links.
  - The pin test of the refused form calls the same step. The render pins thus measure the drops of `ready` and not a second copy of them.
  - Gain, measured with C1: the refused end of `grid_of` falls from 126 708 733 B to 64 784 637 B.
  - C2a moves the refusal of `ready` from lines 150 to 152 of `prepare.rs` to later lines. Lines 148 and 149 stay.
- (d) C2b: `GridTexts::stored` drops the `ParameterValue` after `value.texts(tree)?` and before the limit texts exist.
  - `ValueTexts::from_stored` takes the `Vec<LeafText>` by value and moves each text.
  - The drop frees 10 796 992 B (sum of the measured sites) before the limit texts. It lowers the phase of the limit texts and no pin.
  - After C2b, the `GET` and the read-only page peak in the build at most at about 60 672 000 B (upper estimate).
- (e) C2c: a limit row holds the text of its path as a `String`.
  - `LimitSet::new` parses each text for its check against the tree. It keys the row by the `Display` text and writes that text into the row.
  - A literal such as `[01]` thus cannot put a key that is not canonical into the set.
  - Gain, estimate: 16 777 216 B on each grid input, in the `GET` and in the refused answers.
  - The texts of `grid-limits.html` stay the same, because the canonical text equals the `Display` of the path.
- (f) C2d: `extended` of `plant/leaf_path.rs` allocates the exact length.
  - The red test asserts `capacity() == len()`. The test depends on `collect` of a `TrustedLen` chain. A later `std` can fail it without a change of `extended`.
  - Gain, estimate: 15 728 640 B in the stored phase. The gain reaches the `GET` peak only after C3a.
- (g) C3a: the row model gets compact leaf rows in four groups of fields.
  - `GridRow::Mode` and `GridRow::Toggle` hold a box. A row then has 16 B. The `Vec<GridRow>` falls from 3 932 160 B to about 524 288 B (estimate).
  - A `Copy` type `InputId` names the value input and the limit input. Its `Display` writes the id of today. `inputs_of_field` keeps its sort on the length of the id text, then the id text.
  - The template writes the names, the row ids, and the hidden limit path from numbers and the row path. A `root_label` of `GridView` holds the label of the empty path.
  - The hints hold a `Copy` hint key. `type_text` becomes a `Display` view.
  - The `ids` map stays. It maps each path text to its `LeafIds` (ADR-0039 (n)). The rows of closed groups stay (ADR-0039 (l)).
  - Gain, estimate: the held grid of the `GET` falls from 31 574 502 B to about 13.7 M. The memo gives about 9 M for a variant that maps each path to a row number.
  - After C3a, the `GET` peaks in the render at about 36.3 M (estimate). The refused form holds about 46.5 M, and the phase of mark 2 decides its peak.
- (h) C2e: `ready` drops `value` before it calls `limit_list` when a field line exists. The owner accepted this part on 2026-11-28.
  - The refusal step of item (c) then takes `value` only. It drops `value` and calls `limit_list` itself. The pin test calls no `limit_list`.
  - The limit list still comes before the refusal. The route test with the bad `max_length` text thus keeps its proof.
  - Gain, estimate: the phase of mark 2 falls from 62 245 184 B to about 40 297 344 B. With C3a, the page phase of 55 416 520 B is the refused peak.
  - The margin to the refused target is then 5 543 152 B (estimate). Without C2e, the refused target is likely missed by 1 285 512 B.
  - C2e moves `limit_list` from line 149 of `prepare.rs`.
  - Task 3.5 folded `refuse_checked` and the flag `limit_error` of item (c) into `refuse_dropping`. The final code has neither of them.

### The pins

- (i) Each code task measures the whole heap suite, because each part builds the grid of each grid answer.
  - The suite pins 51 peaks: 26 request peaks and 25 render peaks. Seven route test files hold the pins.
  - A pin update lowers each pin whose measured value is below its baseline. A fall of a request peak of at most 1 864 B is noise, so that pin stays.
  - A pin never rises. A rise inside `PEAK_SLACK` keeps the old pin and the task reports it. A rise above it fails the heap test.
  - A pin is thus a reference value. The latest measured value can differ from it by noise or by a rise inside `PEAK_SLACK`.
  - A task never changes a pinned length or SHA-256. ADR-0223 (t) keeps its method.

### The row model at `cdca4d2`

- (j) At the peaks of the three profiled answers on `cdca4d2`, the row model holds 0 B.
  - The built grid of the `GET` holds 31 574 502 B at `cdca4d2`. Its HTML holds 22 569 867 B. The grid is thus larger than the HTML.
  - The risk of ADR-0223 line 298 therefore holds for the size of the grid at `cdca4d2`, not for its peaks.
  - After C3a, the grid is about 13.7 M (estimate), so it is smaller than the HTML.
  - Task 4.1 gave an upper bound of the held grid after C3a: 13 928 536 B. The risk no longer holds. The section "Measured numbers" gives the numbers.

### Amended items

- (k) ADR-0223 Context line 43 gets this text: "The row model holds the same texts as the HTML. At `cdca4d2`, the built grid of the `GET` holds 31 574 502 B against an HTML of 22 569 867 B."
- (l) The section "Measured numbers" of ADR-0223 stays a record of the render peaks at `cdca4d2`. This ADR amends its table and its lines 266 to 271.
  - Lines 266 to 268 give the render peak of the refused round 1 page. Lines 269 to 271 give the request peaks of the saves.
  - ADR-0223 (v) stays a record of the old render peaks, as ADR-0225 (m) says. The section "Measured numbers" of this ADR gives the new peaks.
  - Line 272 of ADR-0223 stays, as ADR-0225 (r) says. This ADR records only new measured values of the save request peaks. The later change still decides their budget.
  - The table of this ADR is for the route fixture of 16 384 leaves. Round 1 sends a body of 4 096 leaves (ADR-0222 (c)). This ADR thus gives no new sum for round 1.
- (m) ADR-0225 Context line 16 changes its meaning of "the later change". The later change is the next change after `grid-build-memory`.
  - The new meaning also applies to ADR-0225 (r). The budget `form.grid_memory`, the write check with `E-WEB-018`, A54, and the bound on parallel `GET` pages stay with that change.
  - ADR-0225 (t): the two pins at the cap get new measured values. The section "Measured numbers" of this ADR records them.
- (n) ADR-0222 Context line 20 cites the lines 148 to 152 of `ready`. C2a moves lines 150 to 152.
  - C2e also moves `limit_list` from line 149. ADR-0222 lines 124 to 125 and line 208 cite that line as the pin of the order of the limit list. The final lines of `prepare.rs` are these:
  - `ready` starts at line 143. The call of `leaf_texts` is at line 152. The refusal for a field line is at lines 154 and 155.
  - The call of `limit_list` is at line 157. The refusal for a bad limit list is at lines 158 to
    160. The `match` that builds `Ready` starts at line 162.
  - The step `refuse_dropping` starts at line 120 and calls `limit_list` at line 128.
  - ADR-0222 line 127 says that `refuse_checked` builds the line of the limit row again. That function is gone. `ready` returns `refuse_dropping` at once when a field line exists.
  - `refuse_dropping` drops the value texts. Then it parses the limit rows once against the grid, so the line of each bad maximum length names its input.
  - ADR-0225 line 24 cites `refuse_checked` at `prepare.rs:117-124`. That function is gone. `refuse_dropping` at lines 120 to 137 builds the grid of the sent texts of a refused form.
  - The option lines of ADR-0225 stay a record. Line 123 (Option E) cites the same `prepare.rs:117-124` as the reason to reject that option. The line states no current fact, so this ADR does not amend it.
  - C2a and C2e lower the memory of each round 1 body. ADR-0222 line 207 names this risk. Round 1 stays a report (ADR-0225 (n)).
- (o) These items keep their text: ADR-0223 (k), (p), (q), and (t), and ADR-0039 (l) and (n).
  - The memory of a grid answer stays at two parts (ADR-0223 (k)). The save builds the grid only when it renders it (ADR-0223 (p)). The HTML and its SHA-256 stay (ADR-0223 (q)).

### Status and documents

- (p) This ADR has the status "Accepted". Task 4.1 set it, because both targets are met. The section "Measured numbers" records the peaks.
  - The next three lines are the rule that task 4.1 followed:
  - "Accepted" when both targets are met. This ADR then records the measured peaks.
  - "Accepted" also when the code misses a target and the owner merges the code. This ADR then records the miss.
  - When the owner does not merge the code, this ADR stays "Proposed". The three notes "Amended by ADR-0226" then go out of the branch before a later merge.
- (q) No requirement changes behavior, so `web-ui` has no delta. The requirement "Peak memory of a grid answer" of `operations` names the SHA-256 pin.
- (r) `reliability.md` §7.8 cites the pins of ADR-0223. This ADR amends ADR-0223, so `docs/architecture/` needs no change.
- (s) The change `machine-link` cites ADR-0224 for its own decisions. `main` holds ADR-0224 for `mimalloc` and ADR-0225 for the cap, and this ADR takes 0226. The change `machine-link` takes the next free number at its apply.

## Measured numbers

The phases at `cdca4d2` and after the first parts:

| Answer and code | Phase | Peak (B) |
|---|---|---|
| `GET` `en`, `cdca4d2` | build of the grid, in `LimitSet::new` | 106 201 040 |
| `GET` `en`, with C1 | `GridTexts::stored` | 72 040 843 |
| `GET` `en`, with C1 | render: view and HTML held | 54 149 256 (held after the step) |
| `GET` `en`, with C1 | build of the grid above the inputs | 35 684 144 |
| refused `en`, `cdca4d2` | build of the grid, in `LimitSet::new` | 173 268 309 |
| refused `en`, with C1 | end of `grid_of` | 126 708 733 |
| refused `en`, with C1 and C2a | end of `grid_of` | 64 784 637 |
| refused `en`, with C1 and C2a | leaf texts and limit list held together | 62 245 184 |
| refused `en`, with C1 and C2a | page of the error layer | 55 416 520 (held after the step) |

- The build with C1 peaks at most at about 60 672 000 B (upper estimate: 24 987 808 + 35 684 144). `LimitSet::new` consumes its input vector before that peak, so a part of the inputs is free then.
- The phase of mark 2 lies before the grid. Only C2e changes it.

The table lists the raw measured values of the final run of the heap suite on the branch, without `PEAK_SLACK`. The label of the run is `t35`.
The table is for the route fixture of 16 384 leaves. The length is the length of the answer in bytes. The answer `largest_save_redirect_pl` has no body and no render peak.

| Answer | Status | Length (B) | Request peak (B) | Render peak (B) |
|---|---|---|---|---|
| `deep_shape_page_pl` | 200 | 29 362 342 | 183 996 723 | 57 989 683 |
| `largest_again_notice_htmx_pl` | 200 | 22 451 039 | 187 025 150 | 36 379 516 |
| `largest_again_notice_page_pl` | 200 | 22 453 500 | 187 025 150 | 36 382 410 |
| `largest_again_refused_htmx_pl` | 409 | 22 517 431 | 243 763 059 | 45 036 039 |
| `largest_again_refused_page_pl` | 409 | 22 519 615 | 243 763 059 | 45 041 692 |
| `largest_cap_all_htmx_pl` | 200 | 48 004 340 | 76 038 426 | 72 775 922 |
| `largest_cap_switch_htmx_pl` | 200 | 56 677 591 | 76 324 409 | 73 061 883 |
| `largest_page_en` | 200 | 22 569 867 | 163 423 651 | 36 498 403 |
| `largest_page_fragment_pl` | 200 | 22 518 784 | 163 423 658 | 36 447 862 |
| `largest_page_pl` | 200 | 22 521 311 | 163 423 651 | 36 450 389 |
| `largest_read_page_pl` | 200 | 6 331 619 | 132 556 885 | 31 979 736 |
| `largest_read_save_pl` | 200 | 6 327 677 | 318 202 842 | 6 327 757 |
| `largest_refused_htmx_en` | 422 | 27 706 793 | 106 454 833 | 55 414 475 |
| `largest_refused_htmx_pl` | 422 | 27 658 249 | 106 406 777 | 55 317 421 |
| `largest_refused_lines_htmx_pl` | 422 | 33 315 879 | 208 436 710 | 87 373 501 |
| `largest_refused_lines_page_pl` | 422 | 33 318 063 | 208 434 846 | 87 376 376 |
| `largest_refused_page_en` | 422 | 27 708 942 | 106 455 127 | 55 420 092 |
| `largest_refused_page_pl` | 422 | 27 660 433 | 106 407 072 | 55 323 074 |
| `largest_save_htmx_pl` | 200 | 22 515 938 | 314 521 796 | 22 516 579 |
| `largest_save_redirect_pl` | 303 | 0 | 314 519 932 | none |
| `largest_switch_fields_htmx_pl` | 200 | 22 516 281 | 187 022 810 | 45 906 870 |
| `largest_switch_fields_page_pl` | 200 | 22 518 742 | 187 022 810 | 36 447 607 |
| `largest_switch_join_htmx_pl` | 200 | 31 838 777 | 187 022 777 | 63 116 140 |
| `largest_switch_join_page_pl` | 200 | 31 841 238 | 187 022 777 | 62 979 373 |
| `string_shape_page_pl` | 422 | 27 510 269 | 55 039 011 | 55 022 647 |
| `wide_shape_page_pl` | 200 | 22 222 695 | 46 706 614 | 42 972 860 |

The targets of item (a):

- The `GET` target is at most 49 653 707 B. It applies to `largest_page_en`. The render peak of `largest_page_en` is 36 498 403 B. The target is met, with a margin of 13 155 304 B.
- The refused target is at most 60 959 672 B. It applies to `largest_refused_page_en`. The render peak of `largest_refused_page_en` is 55 420 092 B. The target is met, with a margin of 5 539 580 B.

The pins against the logs, under the reference rule of item (i):

- The suite has 51 pin constants: 26 request peaks and 25 render peaks. A run of 26 answers compares each constant with its log value.
- 48 constants equal the log value. 23 answers match in both constants, or in the one constant that they have.
- Three request pins are 1 864 B below the log value: `largest_again_refused_page_pl`, `largest_read_save_pl`, and `largest_refused_lines_htmx_pl`.
  - Item (i) names a difference of at most 1 864 B as noise. The pins stay, and each pin is still not above its log value.
- The answer `largest_save_redirect_pl` has no render pin, because it renders no page. Its request pin equals the log value.
- No render pin differs from its log value.

The upper bound of the held grid of the `GET`:

- The render peak of `largest_page_en` is 36 498 403 B. Its page length is 22 569 867 B. The difference is 13 928 536 B.
- The grid is at most 13 928 536 B, because the peak also holds the page and the other data of the render. This is below the page length.
- The risk of ADR-0223 line 298 ("the row model is larger than the HTML") therefore no longer holds after the change. At `cdca4d2`, the grid held 31 574 502 B against an HTML of 22 569 867 B.
- The bound is about 0.23 M above the estimate of item (g), which is about 13.7 M. The bound is an upper limit and not a measured size of the grid.

## Consequences

### Positive

- The build of the grid holds fewer copies of its inputs. The peak of the `GET` and of the refused form falls, and the HTML stays the same.
- The later change plans its budget on the new peaks, with a smaller grid than at `cdca4d2`.
- Each lowered pin is a measured value. A rise stays inside `PEAK_SLACK` or fails the heap test.
- The change adds no setting, no error code, and no migration. No stored data changes.

### Negative

- The template writes each id at render time. The render does more work for each input, and it holds no id string between two inputs.
- Closed: a target could miss after the last task. Task 4.1 met both targets. The render peak of `largest_page_en` is 36 498 403 B against 49 653 707 B. The render peak of `largest_refused_page_en` is 55 420 092 B against 60 959 672 B.
- The change touches the code of `recipe-web` and one function of `recipe-domain` (item (f)). The review of each part is longer than for a pin change.

### Risks and mitigations

- Closed risk: without C2e, the refused target could miss. The owner accepted C2e, and task 3.5 ran it after C3a. The render peak of `largest_refused_page_en` was 55 420 092 B, below the target of 60 959 672 B.
- Closed risk: the `GET` estimate could be wrong. Task 4.1 measured it. The render peak of `largest_page_en` was 36 498 403 B, below the target of 49 653 707 B.
- Risk: a wrong query of `has_index_at` changes a mode row.
  - Mitigation: the SHA-256 pins find it. Task 2.1 adds guard cases on trees that resolve their paths, with an index `[-1]`, the members `.a` and `.ab`, and an index `[1,2]`.
- Risk: C3a writes an id or a name wrong, or changes the order of the fault lines.
  - Mitigation: the route tests pin each SHA-256. Task 3.2 adds a guard case with at least eleven element inputs. It asserts that `limits-2-min` comes before `limits-10-min`.
- Risk: C2d changes every walk of `recipe-domain`.
  - Mitigation: the walks keep their order and their content. `cargo test -p recipe-domain` runs each walk.
- Risk: a render pin measures a copy of `ready` that differs from `ready`.
  - Mitigation: the copy calls the refusal step of `ready`. The request pins run `ready` through the router.
- Risk: a code task takes more than 2 hours.
  - Mitigation: task 1.2 measures the local times. A code task that does not fit splits into a code task and a measurement task.

## Related

- ADR-0039 (l), (n): the closed groups and the lookup of the line under an input. They keep their text.
- ADR-0041: the list of bad fields
- ADR-0138: the changed form body
- ADR-0222, amended by this ADR: the lines of `ready` and the round 1 bodies
- ADR-0223, amended by this ADR: the Context and the measured numbers
- ADR-0225, amended by this ADR: the later change, and the pins at the cap
- `reliability.md` §7.8, §7.11
- `overview.md` §9: A26
