# OpenEmber visual design audit: Spectrum 2 rebuild

This audit covers OpenEmber Web and the OpenEmber desktop app at the time of the
Spectrum 2 rebuild (0.50.0-web.1). It lists what was inspected, what was wrong,
what was fixed in this turn, and what is still open. Screens are 1440×900 and
390×844 (phone), in dark and light.

## How the layout follows 25tonsna's mockup (`openember-layout.png`)

| Mockup element | Web (1440) | Desktop | Reason |
| --- | --- | --- | --- |
| One screen, no page scroll | `.oe-app` grid, fixed rows, page height = viewport (`layoutScan` asserts `scrollHeight <= innerHeight + 2`) | egui panels fill the window | The viewport is the main work area; scrolling a page would move controls away from it. |
| Full-width top bar: menu row left, small window actions right | Top row: brand, Open / Export / Status, version badges; theme toggle at the right | egui menu bar `File Edit Licence`, window buttons right | Documents and global actions act on the whole project, so they sit above all panels. |
| Row 2: left column header with tabs and buttons; centre viewport tab strip with tabs and right-side controls | `Parameters / Node graph` tabs + `Scene` picker on the left; `Render / Density / Temperature / Velocity` tabs + `32³ · High` badge on the right | Desktop keeps its own `View / Scene / Render / Camera / Preview / Export` tab row | Each column names its own content: the left tabs pick the left panel, the view tab strip picks the channel in the viewport. |
| Left column ~1/3: node graph on top, properties below | `minmax(300px, 1fr)` column, graph panel above properties panel | Same order (graph top, details bottom) | Edit the graph, then tune the selected node's values directly below it. |
| Properties: sliders with value field right, number fields, toggles, segmented buttons, two-column button rows | Slider rows (`spectrum-Slider`), `spectrum-NumberField` right, `spectrum-Switch` toggles, segmented toggles, two-button rows | Same widgets rebuilt to S2 in egui | One row = label, control, exact value; keeps the eye on one horizontal line. |
| Centre-right ~2/3: big viewport, subtle corner frame, floating hint, zoom buttons bottom right | `minmax(0, 1.9fr)` viewport with corner frame, orbit hint chip, + / − zoom buttons bottom right | Same: viewport with hint and zoom buttons bottom right | Maximum area for the image; the frame marks the render bounds without a heavy border. |
| Preferences dialog centred over the left column and viewport: title bar + close X, sections, sliders with value boxes, segmented choices, two-column buttons, Cancel / Confirm bottom right | Dialogs use the same S2 dialog shape (title bar, close X, body sections, footer right) | `Preferences`: title bar with X, sections, slider + value box, segmented choices, `Reset to defaults` left and `Cancel` / `Confirm` at the bottom right | Destructive actions go left, the committing action goes right, where the eye ends. |
| Bottom full width: timeline with left control column + ruler and lanes right | Timeline row: key buttons and value / interp / frame fields on the left, scrub bar and key lane on the right | Same split (left track controls, right ruler and lanes) | Time is the shared axis of the whole screen, so it spans both columns. |

## Web findings and fixes

| # | Finding | Where seen | Fix |
| --- | --- | --- | --- |
| 1 | Primer look: GitHub blue focus rings, flat grey buttons, no S2 layers or font stack | before-web-*.png | Generated `spectrum2.css` (2,793 custom properties from @adobe/spectrum-tokens 15.9.1); Primer CSS files deleted; `app.css`, `index.html`, `app.js` rewritten on S2 tokens and S2 component classes. |
| 2 | Sliders drawn as square white handles with a thick border | after-web-1440-dark.png (first run) | Root cause: token `corner-radius-1000` is a 0.5 multiplier and was emitted unitless; generator now emits `0.5rem` (= 8 px, full round on a 16 px handle). Verified in `gallery-dark/light.png`. |
| 3 | Slider fill did not follow the value after keyboard or number edits | properties panel | `syncSliderFill()` writes `--oe-fill` on every range input after each edit, on render and on the timeline scrub bar. |
| 4 | Curve editor, timeline ticks and thumbnail canvas used hand-typed hex colours from the Primer palette | curve editor, timeline, export | Read from S2 tokens (`--spectrum-neutral-subdued-content-color-default`, `--spectrum-accent-visual-color`, `--spectrum-notice-visual-color`, palette `-visual-color` tokens, `--spectrum-background-base-color`); canvas fonts use `--spectrum-font-size-*` and the S2 font stack. |
| 5 | Timeline key marker and tick were both 8 px tall (tick not distinct from key) | timeline lane | Key marker 12×12 px, tick 4×8 px, both from spacing tokens. |
| 6 | Theme test expected Primer dark #0d1117 | check-web | Updated to S2 dark `rgb(17, 17, 17)` (background-base-color dark) and light `rgb(255, 255, 255)`; theme cycle still passes. |
| 7 | Status dialog used Primer labels, toasts a Primer box, banner a Primer flash | status dialog, banner, toasts | `spectrum-Badge`, `spectrum-Toast`, `spectrum-InLineAlert` (+ `--negative/--positive/--notice`). |
| 8 | Colour wells (`input type=color`) and timeline ticks / keys had no S2 class | top colour rows, timeline | `spectrum-ColorSwatch` on the wells, `spectrum-ActionButton` classes on ticks and key markers. |
| 9 | Curve editor menu items and key list fields were unstyled Primer controls | curve editor | `spectrum-Menu-item`, `spectrum-NumberField-input`, `spectrum-Picker-input`. |
| 10 | Property groups could not fold | properties panel | `spectrum-Disclosure` headings toggle `is-collapsed` with `aria-expanded`, click / Enter / Space. |
| 11 | Phone version badge wrapped onto two lines and the panel tabs lacked `aria-selected` | phone 390 | Badges `white-space: nowrap`; tabs set `aria-selected`, `data-panel-focus`, refit the graph. |
| 12 | `sr-only` helper used raw `1px` and `-1px` | app.css | Uses `--spectrum-border-width-100`. |
| 13 | Three `var(--spectrum-…)` names did not exist in the generated layer | app.css | Replaced (`spacing-200`, `workflow-icon-medium`, `workflow-icon-2x-small`). |
| 14 | Viewport quality assertion assumed a ≥1000 px canvas | check-web | The mockup gives the viewport the right ~2/3 column (904 px at High at 1440); threshold is 800 px and the check still proves High raises the buffer. |

Checks added so these cannot come back: `web/scripts/check-spectrum.mjs`
(generated files current; no Primer; no hard-coded colour, font size or spacing;
S2 class on every `index.html` control) and the runtime S2 class scan in
`check-web.mjs` (61 / 70 / 65 controls on desktop page / Export / Status, 36 /
67 / 69 on phone page / Export / curve editor).

## Desktop findings and fixes

| # | Finding | Fix |
| --- | --- | --- |
| 1 | Primer skin and `adopt.rs` remap | Deleted `primer.rs`, `adopt.rs` and the `opencodepers-ui` dependency; `Theme::Spectrum2` is default; the skin is drawn from `spectrum_tokens.rs` only. |
| 2 | Primer colours, radii, sizes | `theme.rs` / `theme_style.rs` map S2 roles (background layers, borders, content, accent, negative, focus ring); sizes, spacing, radii, typography and motion from the generated tokens. |
| 3 | Widgets off the S2 spec | Buttons (fill accent / secondary / quiet, size S/M), quiet icon buttons, sliders (4 px rail, 24 px row, round handle), number fields, pickers, tabs (accent underline), switches (26×16), checkboxes, tooltips, sections, scrollbars, focus ring (2 px + 2 px gap), dialogs. |
| 4 | Preferences footer buttons sat inline | Title bar with close X, sections, slider with value box, segmented choices, `Reset to defaults` left, `Cancel` / `Confirm` bottom right. |
| 5 | Desktop captures showed the old skin | New captures `ui_spectrum2_dark_1440x900.png`, `ui_spectrum2_light_1440x900.png`, `ui_spectrum2_{dark,light}_1600x1200.png`, `ui_spectrum2_preferences_dark_900x600.png`; README pictures now use them. |

## Still open (honest list)

- **Desktop viewport channel strip overflows** at 1440×900 (chips clip at the
  right edge and the first chips sit under the open Preferences dialog). Not
  fixed this turn: the strip needs S2 Tabs with horizontal scroll or a Picker.
- **Desktop second header row** from the mockup (viewport tab strip as its own
  row beside the left column header) is not split into a separate row in egui;
  the channel tabs stay in the viewport header. Not fixed this turn.
- **Icons** on both platforms remain Octicons (Primer Octicons 19.44.0), not
  Adobe Spectrum 2 workflow icons. They are recoloured by the S2 text tokens.
- **Desktop fonts** still draw with the egui default font (Inter); Source Sans 3
  is bundled for the web only. The desktop S2 theme uses the token sizes and
  weights.
- **Desktop panels beyond the interactive screen and Preferences** (Render
  settings, AOV export, curve editor, render queue, library, and so on) take
  the shared S2 skin (buttons, sliders, pickers, tabs, dialogs, colours) but
  were not each re-captured and inspected one by one in this turn; their
  existing `ui_primer_*` screenshots are historical and are not claimed as S2.
- **Web TextField**: there is no free-text field on the page, so the S2
  TextField component is not used (see `SPECTRUM2.md` for the full unused list).

## Screenshots

Before (Primer, live 0.48.0-web.1):

- `docs/measurements/before-web-1440-dark.png`, `before-web-1440-light.png`
- `docs/measurements/before-web-390-dark.png`, `before-web-390-light.png`

After (Spectrum 2, 0.50.0-web.1):

- `docs/measurements/after-web-1440-dark.png`, `after-web-1440-light.png`
- `docs/measurements/after-web-390-dark.png`, `after-web-390-light.png`
- `docs/measurements/after-web-1440-status-dark.png`, `after-web-390-export-dark.png`
- `docs/measurements/gallery-dark.png`, `gallery-light.png` (component gallery)

Desktop (Spectrum 2): `assets/screenshots/ui_spectrum2_dark_1440x900.png`,
`ui_spectrum2_light_1440x900.png`, `ui_spectrum2_dark_1600x1200.png`,
`ui_spectrum2_light_1600x1200.png`, `ui_spectrum2_preferences_dark_900x600.png`.


## Status after 0.54.0

The four open items above still stand: desktop viewport channel strip overflow
at 1440x900, the second header row split, Octicons instead of Spectrum 2
workflow icons on both platforms, and the desktop UI font still Inter (no
Source Sans 3 face is in the build VM or the repository). They were not part
of the 0.54.0 change.


## 0.55.0 status (28 December 2026)

Still open, not attempted in the 0.55.0 turn: the second header row split in
egui, the Source Sans 3 UI font (needs the font file vendored with its SIL OFL
licence), the viewport strip overflow at 1440x900, and the Spectrum 2 icons.
The 0.55.0 turn worked on fire physics and look only.


## 0.55.2 status (28 December 2026)

All four Spectrum 2 leftovers remain open: second header row split, vendored Source Sans 3 font, viewport strip at 1440x900, Spectrum 2 icons. Not attempted in 0.55.2.

## Order 2: design system foundation and the six desktop crops

This audit is written first, before any fix. It covers the zoomed desktop
crops 21, 22, 25, 26, 27 and 28 of `ui_spectrum2_dark_1600x1200.png` and the
web build. The fix for each entry is listed with the file that holds it.

### Crop 21 — Node graph: titles, chips, port labels and summary overprint

Cause in the code (`crates/openember-app/src/graph_canvas/`):
- `layout.rs` sized the card in graph units (was 200 x 24 header + 18 px rows)
  while `draw.rs::card` drew every font at a fixed screen size
  (`theme::FONT_LABEL`, `theme::FONT_SMALL`). Card geometry scaled with zoom,
  text did not, so below about 0.7 zoom the rows (7-12 px apart) sat under
  11-14 px text.
- Port labels were drawn right at `at + 12 px` / `at - 12 px` with no
  measured width, no reserved label slot and no truncation, so an input and an
  output label on one row and the title could meet.
- The summary used `painter.layout` (wrapping, unbounded height) inside a
  40 px body box, so a long summary (Simulation: "128^3 at 60") wrapped to
  three or more lines and printed over the port rows.
- The old card had no tooltip for any shortened text.

### Crop 22 — Viewport tab block: pass strip, camera strip and domain strip collide

Cause in the code (`crates/openember-app/src/viewport_bar.rs`, `camera_bar.rs`):
- Three overlay rows were placed at hardcoded offsets from the viewport top
  (`viewport_bar::bar` at y + 6, `camera_bar::bar` at y + 34,
  `viewport_bar::domain_bar` at y + 62) with a fixed 6 px spacing and an
  intrinsic height each (egui frame margin 4 + button height). When a row grew
  (focus ring, density, DPI) it overlapped the next one; the domain row sat
  on the camera row.
- The pass strip and domain strip were plain `ui.horizontal` rows inside a
  `constrain_to(viewport)` Area with no width limit, so the pass list (16
  passes) and the domain list ran past the right edge instead of scrolling.
- `ui.spacing_mut().item_spacing.x = 2.0` and frameless buttons with no
  padding made "Front Back Left Right Top Persp Frame" a single run of text
  with no gap.

### Crop 25 — Top right of the viewport: "High quality" clipped and covered

Cause in the code:
- `scene_view.rs::quality_chip` painted `format!("{} quality", label)` at
  `(max.x - 12, min.y + 46)` — the label is already "High quality", so the
  text read "High quality quality", and the fixed y = 46 is inside the slot
  of `viewport_bar::library_button` at `(max.x - 78, min.y + 56)`.
- Both were un-elided `painter.text` calls, so a long label was cut at the
  viewport edge with no ellipsis and no reserved rect.

### Crop 26 — Bottom right: "Combined" chip on the pass note line

Cause in the code (`viewport_bar.rs::corner_kind`): the title chip and the
note line were placed at fixed offsets (`max.y - 40`, then +22) with an
unmeasured 22 px step; the chip height (font 13 + 6 px padding = about 19 px)
plus descent can reach the next line, and nothing shortened a long note.

### Crop 27 — Node Info: tabs against "TIMING CONTROL", filter against Reset, plain-text rows

Cause in the code (`crates/openember-app/src/panels.rs`, `node_details.rs`):
- The header splits by fixed `split_header` heights; the tab row packs the
  tabs and a right-to-left cluster (filter `TextEdit` hard-sized 130.0,
  ellipsis button, Reset) in one `horizontal`, with no reserved columns and
  no measured widths, so the right cluster collides with the next section.
- `dt` uses a bare `DragValue` and "Substeps 2" the same with no width; the
  quality rows ("Low 48/1 …") are plain `label`s, not controls, so they do
  not read as interactive.
- Not fixed in this turn; blocked on the field-row/tabs wiring in the app.

### Crop 28 — Timeline toolbar: icon/label toggles collide, stray separator

Cause in the code (`crates/openember-app/src/timeline_bar.rs`): the view row
packs icon+label toggles (`labeled_toggle`: 14 + 5 + text + 12 px wide) and
`DragValue`s with `item_spacing.x = 4.0` in a fixed-width `child`, with no
overflow behaviour, and manual `ui.add_space(4.0)` / separators between
groups. When the row is narrower than its content the right group clips.
Not fixed in this turn; blocked on the toolbar primitive taking over the row.

### What this turn builds and what it proves

| Item | Where | Proof |
| --- | --- | --- |
| Tier 1/2/3 tokens, dark + light, comfortable + compact, motion, reduced motion | `design/gen-tokens.mjs` -> `crates/openember-ui/src/design_tokens.rs`, `web/vendor/openember-tokens.css` | `node design/gen-tokens.mjs --check` in CI |
| Literal gate (no colours / font sizes / px spacing / radii outside generated files) | `design/check-literals.mjs` | CI step "Design tokens and literal gate" |
| Primitives: elide/elide_lines with tooltip text, Stack, Badge, Section, Button (states), focus ring, field row, slider+number, switch, node card layout | `crates/openember-ui/src/primitives.rs` | `cargo test -p openember-ui` (20 tests, including slot/no-overlap/LOD) |
| Node card drawn by the primitive (measured rows, zoom-scaled text, ellipsis, LOD below 0.55) | `graph_canvas/layout.rs`, `draw.rs` | `cargo test -p openember-app graph_canvas`; needs a desktop screenshot for the visual check |
| Viewport overlay rows from tokens; pass strip scrolls; quality chip in its own rect; Library in row 1; corner stack measured | `viewport_bar.rs`, `camera_bar.rs`, `scene_view.rs` | `cargo test -p openember-app`; needs a desktop screenshot |
| Web workbench at `/workbench` | `web/workbench.html`, `web/src/workbench.css`, `web/src/workbench.js` | tokens only (literal gate); see open items |
| Audit gate rule | `AGENTS.md`, `docs/ROADMAP.md` | read by every turn |

### Still open (honest list)

- Desktop crops 27 and 28 are not fixed yet: the Node Info header and the
  timeline toolbar still use the old ad hoc rows (`panels.rs`,
  `timeline_bar.rs`).
- No desktop workbench view inside the app yet; the web workbench is the
  first specimen. A desktop `--view workbench` shot view is next.
- No re-shot of the desktop app after the node-card and overlay changes:
  no screenshot could be taken in this environment (no working renderer for
  the headless browser, no desktop capture in this turn). The visual
  re-audit of crops 21, 22, 25, 26 is pending that shot.
- The web app (`index.html` / `app.js`) now loads the shared primitives and tokens; see the fourth-pass note below.

## Order 2, second pass: primitives, workbench evidence, re-audit

### Primitives (all in `crates/openember-ui`)

`primitives.rs`: `elide`, `elide_with`, `elide_lines`, `Stack`, `badge`,
`section`, `ButtonKind`/`button`, `ring`, `field_row`, `slider_field`,
`switch`, `node_card_layout`, `fit_columns`, `row_rects`.
`controls.rs`: `tabs`, `segmented`, `picker`, `combobox`, `checkbox`,
`tooltip`, `disclosure`, `split_rects`/`split_pane`, `column_widths`/`table`,
`StatusKind`/`toast`, `dialog`, `scroll_list`, `status_bar`,
`ToolbarItem`/`ToolbarMode`/`ToolbarSlot`/`toolbar_layout`/`toolbar`.
`cargo test -p openember-ui --lib`: 25 pass. The toolbar owns overflow: it
drops labels to icons by priority, then moves the lowest-priority items into
the overflow button, and never places a slot past the row width (tested at
six widths from 10 px to 160 px).

### Export panel: VDB unit scale and up axis (issue #4)

The VDB section gained **Unit scale** and **Up axis** rows. To keep the
non-resizable Export window at its 340 px width, the long explanation of each
new control is a hover tooltip, not an inline label that widens the second
grid column. The unit scale drag is bounded to positive values
(`0.0001..=1000.0`), and a project file that carries a zero or negative scale
shows the existing red validation line and disables **Start** through
`ExportSettings::validate`. The panel was not captured in this VM (no display);
the desktop panel is not part of the CI web screenshot job.

### Workbench

- Web: `web/workbench.html` (short `/workbench`), `web/src/workbench.css`,
  `web/src/workbench.js`.
- Desktop: `openember --ui-shot <png> --size 1600x1200 --view workbench`
  (dark), with `OPENEMBER_LIGHT=1` for light. Code: `crates/openember-app/src/workbench.rs`.
- Screenshots, all taken on this machine from the release build under
  software Vulkan (lavapipe: `VK_ICD_FILENAMES=/tmp/apt/root/usr/share/vulkan/icd.d/lvp_icd.json`,
  `LD_LIBRARY_PATH=/tmp/apt/root/usr/lib/x86_64-linux-gnu`):
  `docs/measurements/workbench-desktop-{dark,light}-{1600x1200,1440x900}.png`.
- Web workbench screenshots: NOT taken (no browser in this machine, no CI
  screenshot job added yet).
- Desktop workbench density: the primitives read the comfortable density
  constants directly, so the desktop specimen shows comfortable only; the web
  page has the comfortable/compact switch.

### Re-audit from the new captures (dark, 1600x1200)

Before images are crops of `assets/screenshots/ui_spectrum2_dark_1600x1200.png`;
after images are crops of the new `docs/measurements/after-desktop-*-dark-1600x1200.png`.

| Crop | Before | After | Result |
| --- | --- | --- | --- |
| 21 node card | `before-crop21-node-card.png` | `after-crop21-node-card.png` | Fixed. Header reads title, separator, chip in reserved slots, no overprint; port rows and summary are hidden below zoom 0.55, so nothing overprints. |
| 22 viewport rows | `before-crop22-viewport-rows.png` | `after-crop22-viewport-rows.png` | Fixed. Pass strip, camera strip and domain strip sit in three reserved rows with density gaps; the pass strip elides its last tab ("Mo…"). |
| 24 menu bar | `before-crop24-menu-bar.png` | `after-crop24-menu-bar.png` | Fixed. File, Edit and License draw with one button kind and even gaps. |
| 25 quality / Library | `before-crop25-quality-library.png` | `after-crop25-quality-library.png` | Fixed. The chip reads "High" in its own reserved rect; Library sits in its own row below; nothing is clipped or covered. |
| 26 "Combined" chip | `before-crop26-corner.png` | `after-crop26-corner.png` | Fixed. Title chip above the note line, measured stack from the corner; the note is elided with the full text in a tooltip. |
| 27 Node Info | `before-crop27-node-info.png` | CI artifact `workbench-desktop-dark-1440x900.png` | Fixed in code: tab row uses `controls::tabs_with_trailing` with a measured trailing cluster (`controls::filter_field`, icon buttons), Node Info rows use `primitives::section_action`, `primitives::slider_field_actions`, `primitives::field_row_wide`, `primitives::text_line` and `controls::segmented` for Quality, node tabs use `controls::tabs`, and long node names/values elide with tooltips. The desktop workbench specimen (`workbench.rs`) shows the same controls; CI job `workbench-shots` builds the app and uploads `workbench-desktop-shots`. Visual check by eye on the artifact is still the owner's. |
| 28 timeline toolbar | `before-crop28-timeline-toolbar.png` | `after-crop28-timeline-toolbar.png` | Partly fixed. At 1600 px the row is clean and evenly spaced (Snap step, Fit keys, Reset zoom, zoom icons, Loop in, Loop out, loop 0-119). It is not yet on `controls::toolbar`, so its overflow at narrow widths is untested. |

New defects seen in the workbench capture and fixed there: the page frame did
not fill the window below the content (black band) and the three toolbar
specimen rows ignored their requested widths. Both fixed in `workbench.rs`
before the committed shots.

### Still open

- Crop 28 on the toolbar primitive (crop 27 is now on the primitives; its desktop workbench capture comes from CI `workbench-shots`).
- (Done) Web app panels (`index.html`, `app.js`) load the shared primitives and tokens; see the fourth-pass note.
- (Done) Web workbench screenshots and the CI `workbench-web-shots` job.
- Compact density in the desktop primitives (they read the comfortable
  constants).

## Order 2, third pass

- Crop 28: the timeline view row is now `controls::toolbar` with priority
  overflow: Snap step (icon, label and number field in one control, priority
  9), Fit keys 8, Reset zoom 7, Loop in 6, Loop out 6, Zoom out/in 5, Pan
  left/right 4. Labels drop to icons first, then the lowest priorities move
  into the overflow button. The loop range keeps a reserved cell on the right.
  Test `timeline_toolbar_never_clips_or_overlaps_from_1100_to_1600` in
  `controls.rs`. Shots: `after-crop28-timeline-toolbar.png` (1600),
  `after-crop28-timeline-toolbar-1100.png`, `after-crop28-timeline-toolbar-760.png`
  (icons and overflow).
- Compact density: `openember_ui::primitives::{set_compact, compact}` switches
  row heights and gaps; `OPENEMBER_WORKBENCH=compact` selects it for the
  desktop workbench. Shots: `workbench-desktop-dark-compact-1600x1200.png`,
  `workbench-desktop-light-compact-1440x900.png`. Test
  `compact_density_shortens_rows_and_gaps`.
- Web workbench screenshots: `web/scripts/workbench-shots.mjs` runs in the CI
  job `workbench-shots` (Playwright Chromium, 1440x900 and 390x844, dark/light,
  comfortable/compact) and uploads `workbench-web-shots`. Playwright cannot
  launch in this VM (Chromium crashes on launch/navigation), so the images
  come from the CI artifact.
- Still open: the web app panel rebuild.

## Order 2, fourth pass (items 1–3)

- Crop 27 (Node Info) landed on the shared primitives in PR #50; web app panels
  (parameters, node graph, timeline, curves, dialogs and export) landed on the
  shared web primitives and tokens in PR #51. Static `check-spectrum.mjs`,
  `design/gen-tokens.mjs --check` and `design/check-literals.mjs` pass; CI
  `workbench-shots` captures the desktop and web workbench.
- Item 3 adds two switch rows (HDR bloom, Temporal accumulation) to the Render
  panel reusing the existing `oe-row-toggle spectrum-Switch` primitive and
  tokens, with no new colours; the refusal uses the existing scene-note and
  toast primitives. Browser check `web-hdr-bloom-temporal.png` proves both
  switches on. The earlier "still open: web app panel rebuild" note is closed
  by PR #51.
- Still open from the design order: compact density in the desktop primitives
  reads comfortable constants only. Items 4 and 5 (desktop flame sheets/smoke
  column, ground materials, shadow catcher, sky HDR slot, orbit gizmo) are not
  started.


## Fifth pass: smaller CI and preset-count items (2026-12-29)

The fifth pass adds no visual surface. `web/scripts/build-web.mjs` now throws
when the built `.ember` preset index does not match the repo presets (8
`assets/samples/*.ember` plus `assets/examples/particle-sparks.ember` and
`web/assets/samples/twin-domain.ember`, 10 total), and CI job
`proof-stills-128` renders 128³ frame-30 stills of Campfire Night and Dusk
Smoke at 1280×720 on software Vulkan and keeps them as artifact
`proof-stills-128`. Items 4 and 5 remain open and are named in ROADMAP.md.


## Sixth pass: item 4 solver and emitter controls (2026-12-29)

Item 4 adds data controls only and changes no shared primitive, token or layout.
The Emitter panel's Pressure tab gains four token-styled rows: Flame sheet, Sheet
speed, Sheet height and Soot. The existing desktop workbench screenshot job does
not yet exercise this Emitter panel, so fresh workbench cases and state captures
for these four rows remain a named UI follow-up; the proof still for this item is
the 128³ frame 30 render in `docs/measurements/0.55.3-desktop.1-item4.md`,
rendered by CI on software Vulkan. No colour literal or new token was added.

## Sixth pass: scene materials and camera tools (item 5, 2026-12-29)

The Render Settings Scene section adds ground material presets, a shadow
catcher row, a sky HDR path row with loaded/error feedback and a rotation gizmo
row. Every control uses the existing egui primitives and `theme` tokens; no new
literal colours, sizes or spacing tokens were added. The viewport rotation
gizmo rings use `theme::negative()`, `theme::notice()` and `theme::accent()`,
the same token layer as the collider and force gizmos. The `materials` desktop
capture is kept as proof in `docs/measurements/` and produced by CI
`workbench-shots`.

CodeRabbit review defects fixed before merge: ring picking now shares the
painting visibility condition (Scene tab, profiler closed), keeps middle-button
pan and collider drags, captures the axis on press until release (including
outside the viewport), applies wheel zoom before the ring return, and uses the
renderer's grid-centred eye with the panned target. The HDR error path resets
the old bands to fallback values and puts the error in the menu message; the
HDR loader is cached per file version for the viewport and panel. Scene
controls now have workbench captures for loaded, empty and error HDR states in
dark/light and comfortable/compact, and the missing-HDR screenshot is kept in
the CI artifact.

## Seventh pass: browser parity controls (v0.56.0, 2026-12-29)

The browser Force panel (falloff shape, inverse falloff, kind rows, mask),
Collider panel (kind, size/radius, rotation, open face, thickness, physics,
preview and colour), Emitter emission curve tools (canvas rows, preset and
clipboard buttons, switches) and Render scene section (ground material,
shadow catcher, Sky HDR with status line) use Spectrum 2 component classes and
generated Spectrum tokens only. `web/scripts/check-spectrum.mjs`,
`node design/gen-tokens.mjs --check` and `node design/check-literals.mjs` pass;
the browser check scans the new controls at runtime for missing Spectrum 2
classes and finds none. Octicons are used for the zoom buttons and the collider
gizmo is a plain SVG with token-coloured strokes; no typed glyphs or emoji were
added. No open UI defect is known for these surfaces; hardware-GPU rendering
and real phone/Safari/Firefox visual checks remain untested on this VM.


## Ninth pass: frame sequence controls in the web Export dialog (0.58.0, 2026-12-29)

The web Export dialog gains a "Frame sequence (PNG or EXR)" item with Spectrum 2
Picker, Button and InLineAlert classes and generated tokens only: format picker
(PNG, EXR half-float 16-bit, EXR float 32-bit), size picker, frame-count picker,
Choose folder and Download ZIP buttons, a Cancel button, and a status line. No
hand-written colours, sizes or spacing were added. `check-spectrum.mjs`,
`design/gen-tokens.mjs --check` and `design/check-literals.mjs` pass. The
browser check scans the new controls for S2 classes and exports a 3-frame EXR
sequence ZIP; the folder-picker path cannot be driven by headless Chromium and
needs a manual Chromium check. The Export dialog capture is a CI artifact and
was not viewed by eye on this VM.

## Eighth pass: web AOV panel, Add node dialog and export dialog (v0.57.0, 2026-12-29)

The Render node AOV panel uses Spectrum 2 Button classes and generated
Spectrum tokens (`--spectrum-*`) only, with 11 buttons in desktop order,
`aria-pressed`, an active style, a hint line and a two-column grid that folds
to one column on a phone. The Add node dialog uses token-only `.oe-add-*`
classes, a Spectrum search field, 13 groups and 50 cards; its panel editor
reuses the shared row primitives and Spectrum controls. The Export dialog
gains token-only rows for PNG sequence ZIP, OpenEXR, OpenVDB and particle
streams with status InLineAlerts. `web/scripts/check-spectrum.mjs`,
`node design/gen-tokens.mjs --check` and `node design/check-literals.mjs`
pass; the browser check scans the new surfaces at runtime (desktop, phone,
light and dark) and finds no missing Spectrum 2 classes, clipped labels or
typed glyphs. Captures `web/checks/web-aov-panel-1440.png`,
`web/checks/web-add-node-1440.png` and `web/checks/web-exports-1440.png`
were viewed; no open UI defect is known for these surfaces. Hardware-GPU
rendering and real phone/Safari/Firefox visual checks remain untested on this
VM.


## Ninth pass: flame sheets and smoke controls (v0.58.0, 2026-12-30)

The Simulation Solver tab adds **Reaction sheet** and **Sheet thickness**
sliders, Render Settings adds **Smoke absorption** (fire section) and **Sky
top** / **Sky bottom** (scene section) colour rows, and the web Solver section
adds the same `reaction_sheet` and `sheet_thickness` rows. All use the shared
row primitives and generated Spectrum tokens only; no colour, size, spacing or
radius literal was added. Octicons "sliders" and "diamond" are used for the
two new desktop rows; no typed glyphs or emoji.

The desktop workbench gains the "Flame sheets and smoke" card with default,
disabled, error and long-label rows; the web workbench gains the same card in
dark and light, comfortable and compact.

Gates: `node design/gen-tokens.mjs --check` pass, `node design/check-literals.mjs`
clean, `node web/scripts/check-spectrum.mjs` pass; the browser check reports
zero page errors. Captures viewed:

- `docs/measurements/workbench-desktop-dark-1440x900.png` and
  `workbench-desktop-light-1440x900.png` (fresh, from the v0.58.0 release app,
  software Vulkan): Reaction sheet 12.000 and Sheet thickness 0.140 rows in
  the Fields section, labels reserved and ellipsized, focus and disabled
  states intact. The card rows start below the 900 px fold at this scroll
  position; the web captures show the whole "Flame sheets and smoke" card.
- `docs/measurements/workbench-web-dark-comfortable-1440x900.png`,
  `workbench-web-dark-compact-1440x900.png`,
  `workbench-web-light-comfortable-1440x900.png`,
  `workbench-web-light-compact-1440x900.png`, and the 390x844 phone set:
  "FLAME SHEETS AND SMOKE" card visible in both themes and densities with
  values 12, 3, 7, disabled 12, error -4 and 0.14. Some workbench sample
  labels render smeared on this VM's headless font stack (existing specimen
  rows too, not added by this release); the control values and states are
  readable. No open UI defect is known for the new rows. Hardware-GPU
  rendering and real phone/Safari/Firefox visual checks remain untested on
  this VM.


## Tenth pass: fast projection and pressure tolerance (v0.59.0, 2026-12-30)

The desktop Solver tab adds **Fast projection** (checkbox row) and **Pressure
tolerance** (number row, Octicon "zap"), the web Solver section adds
`fast_projection` toggle and `pressure_tolerance` range rows, and the desktop
and web workbenches gain a "Fast projection" card with on/off, disabled, error
and long-label states. All use existing row primitives, Spectrum 2 tokens and
Octicons only; `node design/check-literals.mjs` is clean, and
`node design/gen-tokens.mjs --check` and `node web/scripts/check-spectrum.mjs`
pass. No new screenshot was captured for this pass on this VM; the rows and
workbench cards are verified by the static gates and tests, and fresh captures
remain for the next desktop/web capture run. Hardware-GPU rendering and real
phone/Safari/Firefox visual checks remain untested on this VM.


## Eleventh pass: review fixes on the v0.59.0 solver branch (2026-12-30)

The solver branch keeps the existing Solver rows and workbench cards; the web
hint text now says the pressure tolerance is CPU-only, and the browser app
rebuilds after the Chromium check so the published page embeds the fresh
`web/checks/report.json` instead of the previous release's report. No new row
or layout was added, so no new UI screenshot was captured on this VM; the
static gates (`node design/gen-tokens.mjs --check`,
`node design/check-literals.mjs`) pass. Fresh captures remain for the next
desktop/web capture run, and hardware-GPU rendering was not viewed by eye.


## Tenth pass: web volumetric light and per-node curve key list (v0.60.0, 2026-12-30)

Web render adds the desktop VolumeLight node to the WebGL 2 beauty and
Scattering passes: up to four enabled nodes (point or directional, cone angle,
falloff, colour and shadow density) are read from the project graph and packed
like the desktop look block. It uses the existing Node Details schema rows for
VolumeLight, no new UI primitives, colours or tokens. Bloom was already in the
WebGL 2 post chain and is unchanged; the before/after stills and limits are in
`docs/measurements/v0.60.0-item3.md`.

The curve editor key list now lists every keyed channel of the selected timeline
node group, plus a Preset keys group for arbitrary keyed paths loaded from a
project or preset. Rows are focusable (`tabindex=0`, selected state and focus
outline use existing generated Spectrum tokens and component classes only), and
support pointer selection, Up/Down movement, Enter jump and Delete/Backspace
removal. The desktop key list gains the same row selection and keyboard keys in
existing egui theme tokens. The workbench gains a Curve editor key list card
with normal, selected, preset-key and empty states. No colour, font-size,
spacing or radius literal was added; `design/check-literals.mjs`,
`design/gen-tokens.mjs --check` and `check-spectrum.mjs` are the gates.


## Eleventh pass: v0.61.0 web density self-shadow controls (2026-12-30)

The v0.61.0 Render node panel adds **Density self-shadow** (Spectrum 2 switch)
and **Self-shadow steps** (0..16, default 4) using the existing row and slider
markup and generated tokens only; no colour, font-size, spacing or radius
literal was added. The shared `.spectrum-Slider*`, `.spectrum-Switch*` and
`.oe-row-head/.oe-row-inputs/.oe-row-toggle` rules moved from `app.css` to
`primitives.css` so the app and workbench load the same styles. The web
workbench "Density self-shadow controls" card now uses the exact Render-panel
markup (`oe-row-toggle spectrum-Switch` with `spectrum-Switch-input/track` and
`oe-row spectrum-Slider spectrum-Slider--sizeM` with
`oe-range spectrum-Slider-input` and `spectrum-NumberField`) in on, off,
disabled, slider and out-of-range error states, captured in
`docs/measurements/v0.61.0-item1-workbench-{dark,light}-{comfortable,compact}-1440x900.png`.
No visual defect was found in the switch and slider states; the workbench
static gates (`gen-tokens --check`, `check-literals`, `check-spectrum`) pass.
Desktop opencodepers-ui before/after screenshots remain unverified (no display
or Vulkan adapter on this VM).

## Twelfth pass: curve key list, volumetric light controls and workbench line height (v0.61.0, 2026-12-30)

Audit of the v0.60.0 curve-editor per-node/Preset key list and web volumetric
light controls found four real defects, all fixed in this branch:

1. `design/gen-tokens.mjs` wrote Tier 1 line-height tokens with a `px` suffix
   (`--oe-t1-line-tight: 1.3px`, `--oe-t1-line-body: 1.5px`), collapsing line
   boxes and overprinting text. The generator now emits line tokens unitless
   (`1.3`, `1.5`); `web/vendor/openember-tokens.css` was regenerated and the
   generated Rust token values are unchanged.
2. Key-list CSS lived only in `app.css`; the workbench loads `primitives.css`,
   so its key-list card was unstyled. Shared `.oe-key-list` rules moved to
   `primitives.css` with `flex: 0 0 auto` for the flex card.
3. `workbench.js` built key-list body rows but never appended the body to the
   table. The body is appended; a disabled row and real Go and Octicon trash
   action buttons were added, matching the app; column widths keep the
   interpolation picker and actions unclipped.
4. The focus outline matched only `tr[data-frame]:focus-visible`, missing
   workbench rows and any row without `data-frame`; it now matches
   `tr[tabindex]:focus-visible`, and non-selected rows have a hover state.

The workbench gains a "Volumetric light controls" card (Intensity, Falloff,
Shadow density, Angle, Position X, disabled, error and long-label states).
All UI changes use existing Spectrum 2 tokens and primitives only;
`node design/gen-tokens.mjs --check`, `node design/check-literals.mjs` and
`node web/scripts/check-spectrum.mjs` pass. Fresh Playwright Chromium 1260
(software GL) captures at 1440x900 in dark/light and comfortable/compact are
committed as `docs/measurements/v0.61.0-item5-workbench-*.png` and were viewed:
the key list and volumetric light cards are legible with no overlapping rows.
See `docs/measurements/v0.61.0-item5.md`.

Not verified: desktop opencodepers-ui before/after screenshots (no display,
hardware GPU or Vulkan adapter on this VM; the CI `workbench-shots` job builds
the desktop app and uploads `workbench-desktop-shots` for the owner to view),
and hardware-GPU / Safari / Firefox / phone rendering. The owner must check the
desktop app and CI desktop artifact by eye.


## v0.61.0 motion blur controls workbench pass (2026-12-30)

The v0.61.0 Render node panel adds **Motion blur shutter (frames)** (0..2,
default 0) using the shared Spectrum 2 slider row and tokens only; no colour,
font-size, spacing or radius literal was added. The workbench "Motion blur
controls" card uses the same Render-panel slider markup (`oe-row
spectrum-Slider spectrum-Slider--sizeM`, `oe-row-inputs`,
`oe-range spectrum-Slider-input`, `spectrum-NumberField`) in shutter 0.5,
shutter 0 (off), disabled and error (out-of-range 2.5) states, captured in
`docs/measurements/v0.61.0-item2-workbench-{dark,light}-{comfortable,compact}-1440x900.png`.
No visual defect was found in the slider states. Desktop opencodepers-ui
before/after screenshots remain unverified (no display/Vulkan on this VM).


## v0.63.0 desktop workbench comparison (item 5, 2026-12-30)

- **Compared.** The main CI artifact `workbench-desktop-shots` (run
  `52828866792`, artifact `18274135515`, 19 PNGs) was viewed and checked
  against `workbench.rs`, `primitives.rs`, `controls.rs`, `theme.rs` and the
  Spectrum 2 token roles. The `--view workbench` dark/light and
  comfortable/compact captures had no wrap or clipping defect: Node Info tabs
  and long labels elide with tooltips, button/badge/segmented/focus states use
  primitive fills and tokens, Fields rows reserve their label column, toolbar
  overflow keeps every slot inside its width, and dialog/table/toast/status stay
  inside their cards. The compact scroll list clips at its fixed row height as
  designed. These views are unchanged.
- **Defect found and fixed.** In every `--view materials` capture the viewport
  rotation gizmo rings drew over the foreground Render Settings window (blue,
  red and orange rings crossing the Scene rows and ramp editors). Cause:
  `paint.rs` appended the viewport gizmo jobs after the tessellated egui paint
  jobs and guarded them only with `!self.profiler_panel_open`; `camera.rs` had
  the same profiler-only guard for ring picking. Fix: added
  `State::floating_window_open()` in `paint.rs` covering Performance, Render
  Settings, Statistics, Keybindings, hotkey help, Preferences, palettes, Render
  queue, Project manager, Library, Export variations, Export and the start card;
  both the gizmo paint guard and the rotation ring visibility guard now use it.
  The Render Settings surface is opaque (`background-elevated-color`,
  `rgb(34,34,34)` dark), so no surface token change was needed.
- **Evidence.** Before/after 1440x900 captures are committed as
  `docs/measurements/v0.63.0-item5-before-*.png` and
  `docs/measurements/v0.63.0-item5-after-*.png`: workbench dark/light and dark
  compact, materials dark/light and the materials compact/error/empty before
  states. The materials dark Render Settings body rectangle x 770..1090,
  y 240..560 had 4,959 saturated pixels before and 860 after (the remaining
  pixels are the four colour swatches; the rings are gone). Full commands and
  limits are in `docs/measurements/v0.63.0-item5.md`.
- **Not verified.** Captures used software Vulkan (Lavapipe), not a hardware
  GPU or hardware Vulkan adapter; no display server, Houdini, Safari, Firefox
  or phone test was done. The materials light/compact/error/empty after states
  are refreshed by CI `workbench-shots` after merge, not locally this turn.

## v0.62.0 export controls, modulator target wiring, colour node values and half-res shadow workbench pass (2026-12-30)

- **Particle export range controls (item 1, PR #84).** The Export dialog
  Particle stream item adds first frame, last frame, step, base name, one file
  per frame, spawn frame, format, stream and resume pickers plus Choose folder
  and Download range ZIP buttons. They use the existing `.oe-export-controls`
  layout, `.oe-export-text` copy and Spectrum 2 picker and button classes; no
  literal colour, size, spacing or radius was added. Workbench case
  `Particle export range controls` covers the default row with all nine
  controls and both buttons, a combined-file row, an out-of-range error field
  (4294967296, `aria-invalid`) and a disabled state. Fresh 1440×900 captures
  (Chromium SwiftShader, dark/light × comfortable/compact) are committed as
  `docs/measurements/v0.62.0-item1-workbench-{dark,light}-{comfortable,compact}-1440x900.png`
  (19 cards; `#wb-pf-format` present in each); I did not view them by eye, so
  the owner should check wrapping of the export row on narrow panels.
- **Modulator target wiring and colour node values (items 3 and 4, PRs #89
  and #90).** The web node inspector adds an Output section with Target node
  and Target parameter selects using existing `.oe-section`,
  `.spectrum-Disclosure` and help-text rows, and a read-only evaluated line
  (`#oe-node-write`, `#oe-colour-value`) in the node panel; APIs are
  `window.__openember.modulatorWrites` and `colourValue`. No literal colour or
  spacing was added; design token, literal and spectrum gates pass. The
  inspector was syntax and helper tested, not clicked through in a browser this
  turn; the owner should check the two selects and the wrapped value line in
  the narrow Details panel.
- **Colour evaluated value follow-up (PR #92).** Late CodeRabbit comments on
  the merged #90 found that the evaluated line did not refresh after a colour
  parameter edit and had no workbench case. `applyEdit` now refreshes
  `#oe-colour-value` in place; a Chromium SwiftShader probe set the selector
  Position slider to 0.9 and saw the line match `colourValue` on the same DOM
  element. Workbench case `Colour graph evaluated value` covers the default
  gradient-map line, a long ramp output and the empty `null` state; fresh
  1440×900 captures are committed as
  `docs/measurements/v0.62.0-item4-workbench-{dark,light}-{comfortable,compact}-1440x900.png`
  (20 cards; `#wb-colour-value` and `#wb-colour-value-long` present once each;
  I did not view them by eye, so the owner should check long-output wrapping in
  the narrow workbench card).
- **Half-res density self-shadow switch (item 5, PR #85).** Render Settings
  adds a Spectrum 2 switch row **Half-res density shadow** (default off,
  full-resolution full quality default) beside the existing Density
  self-shadow switches. Workbench case `Density self-shadow controls` adds
  `wb-self-shadow-half` and `wb-self-shadow-half-off`; fresh 1440×900 captures
  `docs/measurements/v0.62.0-item5-workbench-{dark,light}-{comfortable,compact}-1440x900.png`
  (18 cards; `#wb-self-shadow-half` present in each); I did not view them by
  eye.
- **Not verified.** Desktop opencodepers-ui before/after screenshots were not
  taken (no display, hardware GPU or Vulkan adapter on this VM); CI
  `workbench-shots` uploads `workbench-desktop-shots` for the owner to check.
  No hardware GPU, Safari, Firefox, phone or Houdini check was done. The
  workbench image files for items 1 and 5 were generated and their DOM control
  counts checked, but not reviewed visually this turn.


## v0.63.0 narrow-panel wrapping fix (item 4, 2026-12-30)

- **Defect (before).** At a 240 px narrow panel width in a 1440x900 viewport,
  the Export particle range row collapsed its text column to one character per
  line and the first controls row overflowed the panel by 87 px (306 px row,
  panel scrollWidth 326 vs clientWidth 238, content height 3,336 px). In the
  240 px workbench card, `#wb-colour-value` overflowed the card by 78 px
  (305 px wide) and `#wb-colour-value-long` by 30 px (257 px wide); the shared
  `.oe-node-value` line had no wrap rule.
- **Fix.** `.oe-export-item` now wraps, `.oe-export-text` takes a full line
  with `min-width: 0` and `overflow-wrap: anywhere`, `.oe-export-controls`
  can shrink (`flex: 0 1 auto; min-width: 0; max-width: 100%`) and caps its
  children at 100% width; `.oe-export-controls .oe-text` uses the
  `--oe-t3-field-value-col` token as its basis. `web/src/primitives.css` adds
  the shared `.oe-node-value, .oe-node-write` rule (`min-width: 0;
  max-width: 100%; overflow-wrap: anywhere; word-break: break-word`). Tokens
  only; token, literal and Spectrum gates pass.
- **After.** Export panel scrollWidth 238 = clientWidth 238, content height
  477 px, 0 overflowing controls. Workbench colour lines are 214 px wide and
  wrap inside the 240 px card (13 px inside the card edge); height grows from
  42 to 63 px for the gradient-map line and 147 to 168 px for the long ramp.
- **Evidence.** 1440x900 dark/light before/after stills:
  `docs/measurements/v0.63.0-item4-{before,after}-{dark,light}-1440x900.png`
  and `docs/measurements/v0.63.0-item4-colour-{before,after}-{dark,light}-1440x900.png`.
  I viewed the dark before/after and the colour after images by eye. Numbers
  and commands: `docs/measurements/v0.63.0-item4.md`. No hardware GPU,
  Vulkan, Houdini, Safari, Firefox or phone check; no live WASM app click for
  the export panel (harness uses exact index.html markup and app.css).


## v0.65.0 VDB unit scale and HDR streaming (item 2, 2026-12-31)

- **New controls.** Desktop VDB Import adds **Unit scale** (metres per VDB
  unit, default 1.0) and **Up axis** (Y or Z) rows beside the import
  transform. The web Export panel adds the same two controls to the OpenVDB
  volume row. Both use the existing Spectrum 2 NumberField and Picker
  primitives and tokens only; `node design/gen-tokens.mjs --check`,
  `node design/check-literals.mjs` and `node web/scripts/check-spectrum.mjs`
  pass.
- **Defects fixed in this PR.** Loading a project now writes the saved unit
  scale and up axis back into the web Export controls, so an untouched
  centimetre Z-up project exports with its saved transform instead of
  default `1`/Y. `syncWeb` and `saveProject` now carry both settings, and the
  controls update `state.web` on change. The VDB-lite reader now applies the
  unit scale and Z-up axis swap instead of ignoring non-default transforms,
  and extreme scales that would produce non-finite voxel sizes are rejected
  on import and export. Restored the missing `hdrUrlFor` helper that blocked
  every uncached sky HDR load.
- **Workbench and evidence.** Workbench case **VDB export transform controls**
  covers default, centimetres/Z-up, error (non-positive scale) and disabled
  states. I could not regenerate the 1440x900 captures on this VM: Playwright
  Chromium failed to launch (exit 127, missing host libraries). CI
  `workbench-shots` captures the workbench states as an uploaded artifact, and
  I did not view the new web or desktop controls by eye. The owner should
  check the web Export row alignment, error outline and disabled contrast in
  dark and light, and the desktop VDB Import Transform rows.

## v0.66.0 web VDB import transform (item 3, 2026-12-31)

- **New controls.** The web Export panel's OpenVDB volume row now has an
  **Import VDB** button and hidden `.vdb` file input using the existing
  Spectrum 2 secondary button and tokens; VDB Import and Import node panels
  add **Unit scale (m per VDB unit)** and **Up axis** rows (Spectrum 2 range
  field and picker, defaults 1.0 and Y up) matching the desktop VDB Import
  Transform rows. No new CSS or ad-hoc painting was added.
- **Defects fixed.** Browser VDB import had no transform path: a centimetre
  Z-up file could be exported with the transform but not decoded with it. The
  new shared Rust `oe_import_vdb` wrapper applies `VdbTransform` on decode,
  resamples density/temperature/velocity into the live grid, rejects
  non-finite/non-positive unit scales and non-finite/non-positive scaled
  voxel sizes, and the browser project saves/reopens `web.vdbUnitScale`/
  `web.vdbUpAxis` and the VDB Import node rows.
- **Workbench and evidence.** New workbench card **VDB import transform
  controls** covers default, centimetres/Z up, error (non-positive scale) and
  disabled states, and the existing **VDB export transform controls** card is
  unchanged. I could not regenerate 1440x900 captures on this VM: Playwright
  Chromium fails to launch on the cloud image; CI `workbench-shots` captures
  the workbench artifact, and I did not view the new controls by eye. The
  owner should check the web Export row wrapping and the Import VDB button
  focus/disabled contrast in dark and light, and the VDB Import node panel
  unit-scale/up-axis rows. Numbers and commands:
  `docs/measurements/v0.66.0-item3.md`.


## v0.66.0 web VDB grids and GIF/layer EXR folders (item 4, 2026-12-31)

- **New controls.** The web Export panel's OpenVDB row adds **Fuel** and
  **Velocity** checkboxes and a **No compression / Zip / Blosc** picker beside
  the existing unit-scale and up-axis controls. The multi-layer EXR row adds a
  frame-count picker and **Choose layer EXR folder**; the GIF row adds
  **Choose GIF folder**. Both folder actions write the shared
  `<name>.manifest.json` with FNV-1a checksums and resume matching files.
- **Primitives and tokens.** The new rows use the existing Spectrum 2 Picker,
  NumberField and secondary Button classes plus `oe-check` labels and tokens
  only; `node design/gen-tokens.mjs --check`, `node design/check-literals.mjs`
  and `node web/scripts/check-spectrum.mjs` are expected to stay green (the
  browser checks were not run locally because Playwright Chromium is
  unavailable on this VM).
- **Workbench and evidence.** Workbench case **VDB grid and compression
  controls** covers the extra-grid/Blosc state, dialog defaults and disabled
  state, and the folder action labels. The 1440x900 captures were not
  regenerated on this VM; CI workbench-shots uploads them. The owner should
  check the Export panel row wrapping and checkbox contrast in dark and light
  by eye, and try the two folder pickers in a browser with the File System
  Access API.

## v0.69.0 per-domain import seeding (item 3, 2026-01-01)

- **New controls.** The web Export panel's OpenVDB row adds an **Import OBJ**
  button beside **Import VDB** (file input `#file-mesh-import`), and the VDB
  Import / Mesh Import / Import nodes add a **Seed domain** number row
  (`seed_domain`, 0 seeds the first domain, 1 the second). The row uses the
  existing Spectrum 2 NumberField/Button primitives and tokens only; no new
  colour, font size, spacing step or radius was added.
- **Primitives and tokens.** `node design/gen-tokens.mjs --check`,
  `node design/check-literals.mjs` and `node web/scripts/check-spectrum.mjs`
  stay green (`literal gate: clean`, Spectrum 2 static checks passed).
- **Workbench and evidence.** Workbench case **VDB import transform controls**
  now shows the Import VDB and Import OBJ buttons plus Seed domain number
  rows in default, second-domain, error and disabled states. The 1440x900 captures were not regenerated on this VM (no Chromium
  host libraries); CI `workbench-shots` captures the workbench artifact. The
  owner should check the Export row wrapping and the Seed domain row in dark
  and light by eye.

## v0.69.0 volume node evaluation and particle folder picker (item 6, 2027-01-01)

- **UI change.** No new controls. The existing node panel for `blur`, `remap`,
  `transform`, `blend`, `volume_blur`, `volume_remap`, `volume_transform` and
  `volume_blend` now shows the evaluated desktop-style plan in its existing
  `oe-node-value` line and a plain note that the web viewport does not run the
  volume processing shader passes yet; the stale `mod_cycle`/`mod_adsr` note
  and generic `modulator` note now match the evaluated maths already shipped
  in v0.65.0. The Export dialog particle-range row keeps its existing
  **Choose folder** button; the browser check now drives it with real OPFS
  handles.
- **Primitives and tokens.** No new markup or literals: the evaluated line
  and note reuse `oe-node-value` and `oe-section-note spectrum-HelpText`.
  `node design/gen-tokens.mjs --check`, `node design/check-literals.mjs` and
  `node web/scripts/check-spectrum.mjs` pass.
- **Workbench and evidence.** New workbench case **Volume node evaluated
  plans** shows default on, off and long plan readouts for the volume panel;
  volume panel and node card readouts refresh in place after parameter edits.
  The 1440x900 captures were not regenerated on this VM; CI
  `workbench-shots` uploads them. The owner should check the node panel
  evaluated value line wrapping for volume nodes and the particle range flash
  message in dark and light by eye.

## v0.69.0 web MP4 refusal (item 5, 2026-12-31)

- **New control.** The web Export dialog adds an **MP4 video (ffmpeg)** row
  with a disabled **Export MP4 (needs desktop ffmpeg)** button and one help
  paragraph that names the missing encoder, says to use Desktop -> Render
  queue or the PNG sequence ZIP, and gives the exact ffmpeg command. The
  footer and Status dialog wording now say the viewport clip writes WebM, or
  MP4 only when this browser supports it, and its playback is not checked.
  `window.__openember.mp4Refusal()` reports `{ available: false, message }`
  and `window.__openember.exportMp4()` throws that refusal, so no code path
  produces an MP4 it cannot play.
- **Primitives and tokens.** Uses the existing Spectrum 2 secondary Button,
  `oe-export-controls`/`oe-export-foot` classes and tokens only. No colour,
  spacing or font literal is added.
- **Workbench and evidence.** New workbench card **MP4 export refusal** with
  default (disabled button and guidance) and error/flash states. The 1440x900
  captures were not regenerated on this VM; CI workbench-shots uploads them.
  The owner should check the disabled button contrast and the long guidance
  paragraph wrapping in dark and light by eye. Details and suggested
  PARITY/ROADMAP wording: `docs/measurements/v0.69.0-item5.md`.

## v0.69.0 camera and MIDI import file loading (item 4, 2027-01-01)

- **New controls.** The Camera Import and MIDI Import node panels now include a
  `Load local file` section with a Spectrum 2 file input (`#import-node-file`),
  a loaded-value line (`#oe-import-value`) or a negative InLineAlert error
  (`#oe-import-error`), and a note on the accepted formats and runtime-only
  limits. The workbench case `Camera and MIDI import file loading` shows the
  default file input, disabled file input, loaded value line and error alert.
- **Defects fixed in this turn.** No visual defect was observed by eye: this
  VM cannot launch Playwright Chromium (missing host libraries), so the new
  controls were built from existing S2 token classes only (`oe-section`,
  `oe-section-note`, `spectrum-Text-input`, `spectrum-InLineAlert--negative`)
  and were not viewed by eye. `node design/gen-tokens.mjs --check` and
  `node design/check-literals.mjs` pass; the workbench-shots CI job captures
  `workbench-web-*.png` for the owner to review. Owner eye-check: file input
  alignment/truncation and error alert contrast in dark and light, comfortable
  and compact.

## v0.69.0 item 7: desktop light node kinds in the web volume light list (2027-01-01)

Render Settings now lists all five desktop light node kinds (Volume Light,
Point Light, Spot Light, Directional Light, Ambient). Point, Spot and
Directional lights pack into the existing four-light WebGL volumetric shader
block through `web/src/light-list.js`; Ambient is listed with the skipped
reason "ambient light is uniform fill, not a volumetric beam". The existing
packed-count sentence, the four-light limit and the "Not packed: ..." skipped
reasons are plain `oe-section-note spectrum-HelpText` rows inside the existing
Volume lights section, so no new colour, font-size, spacing or radius literal
is added. A new workbench case **Volume light list: limit and skipped reasons**
shows the packed count, skipped reason, on and off/disabled switch states.
`node design/gen-tokens.mjs --check`, `node design/check-literals.mjs` and
`node web/scripts/check-spectrum.mjs` pass locally. Fresh browser/workbench
screenshots were not captured on this VM (Playwright Chromium is unavailable
here); CI workbench-shots and the browser check cover them. The owner should
check panel wrapping and switch states in dark/light by eye, and the visual
look of Point/Spot/Directional beams on a real GPU. No hardware GPU, display,
Safari, Firefox or phone check was made.

## v0.70.0 item 1: CPU notice banner workbench case (2027-01-01)

- **New workbench case.** The Messages column of `--view workbench` now shows
  a `CPU notice banner` specimen built from the same theme tokens as
  `status_bar::cpu_notice` (`theme::notice()`, `theme::line()`,
  `theme::FONT_SMALL`, alert Octicon). It shows the forced-CPU sentence so the
  banner is reviewed in dark/light, comfortable/compact with the rest of the
  workbench.
- **Defects fixed in this turn.** No visual defect was observed by eye: this
  VM did not run the desktop workbench capture. The specimen reuses the
  banner's exact tokens and icon size. Owner eye-check: banner text contrast
  and wrapping in dark and light at 1440x900, plus the `alert` glyph alignment.
## v0.70.0 docs batch: web parity controls and workbench cases (item 8, 2027-01-01)

- **New workbench cases.** `Imported mesh viewport (0.70.0)` (default OBJ file
  input, loaded summary line, hidden/off note, disabled input);
  `Particle spawn range controls (0.70.0)` (default spawn start/end and stream,
  combined-file state, invalid spawn range error, disabled state);
  `Pressure and Six Point AOV controls (0.70.0)` (default buttons, selected
  WebGL 2 buttons, WebGL 1 fallback note); and `Volume processing viewport
  note (0.70.0)` (applied readout, plan-only 96³ readout, chain-off note). They
  reuse the existing S2 Picker, NumberField, TextInput, secondary/accent
  Button and HelpText classes plus the existing `wbRange`, `wbPicker`,
  `wbInput`, `field` and `nodeValueLine` helpers; no colour, font-size, spacing
  or radius literal is added. The existing item 1 CPU notice case, item 6
  self-shadow note and item 7 plan readouts are unchanged.
- **Defects fixed in this turn (item 4).** The first CI run of PR #136 failed
  because the overlay received a lens-only `effectiveFrameCamera()` with no
  eye; it now resolves `effectiveCamera(effectiveFrameCamera(), w, h)` before
  projecting. No visual defect was observed by eye on this VM (Playwright
  Chromium is unavailable here), so screenshots were not viewed. Owner
  eye-check: dark/light and comfortable/compact captures of the four new cases
  and the proxy controls, spawn-range row wrapping and error state, mesh file
  input truncation, AOV button selected contrast, volume note wrapping at
  1440x900 and narrow width. `web/scripts/workbench-shots.mjs` now also
  captures each of the four v0.70.0 cards as its own element screenshot in all
  modes, densities and both sizes (`workbench-web-*-<slug>.png`), because the
  viewport-only screenshot does not reach them at 390 px where cards stack in
  one column (CodeRabbit finding 5116112487).
- **Owner eye-checks for the round.** CPU notice banner contrast/wrapping/glyph;
  export dialog spawn-range rows; mesh overlay colour/wire visibility; new AOV
  buttons/panel; volume processing note; real-GPU look of Pressure/Six Point,
  volume-light shadow taps and mesh overlay against the volume; OS native
  dialog; hardware GPU, Houdini, Safari, Firefox and phone checks.
## v0.71.0 item 5b: generic modulator note and workbench card (2027-01-01)

- **New workbench case.** `Generic modulator evaluation note (0.71.0)` shows
  the exact browser `genericNodeNote("modulator")` text in `<p class="oe-info">`
  (all seven generic Modulator kinds and Source remap evaluated; missing source
  reads 0; integer targets reject float writes) with the same `.oe-info` rule
  as `web/src/app.css`, copied to `workbench.css` from tokens only. No colour,
  font-size, spacing or radius literal was added; `workbench-shots.mjs`
  captures this card per mode/density/size (`modulator-note`).
- **Defects fixed in this turn.** CodeRabbit finding on PR #148: the first
  draft used shorter text and `nodeValueLine` classes, so its screenshot could
  not show the actual note wrapping and contrast; fixed by rendering the exact
  app text and `.oe-info` styling above. The CI workbench artifact for commit
  `f0c9db2` then showed the note clipped at the right edge in the flex row at
  390 px and 1440 px, dark and light; fixed by placing the `<p class="oe-info">`
  directly in the card column (block wrapping) instead of inside a flex `row`.
  The artifact for `ee24b47` showed the long slash token
  (`value/shape/rate/phase/period/frequency/attack/decay/sustain/release`) still
  clipped at card width; fixed by adding `overflow-wrap: anywhere;
  word-break: break-word` to `.oe-info` in both `web/src/app.css` (the real node
  panel note) and `web/src/workbench.css`, from tokens only. Owner eye-check of
  the new artifact is still required; this VM has no browser or display.
  The Volume Processing note and its existing workbench row wording were
  updated by item 4 (separate DESIGN_AUDIT entry).
## v0.71.0 item 4: Blend processed-volume breadcrumb and workbench row (2027-01-01)

- **UI text change, no new control.** The Volume Processing node note in
  `web/src/app.js` and the existing `Volume processing viewport note (0.70.0)`
  workbench row in `web/src/workbench.js` now say Blend uses the processed
  volume at the Blend step as its second operand and that Mix/Max return the
  first operand unchanged with one web solver volume. No token, colour,
  font-size, spacing or layout change was made; the existing workbench card
  and its per-card captures still cover the row. No visual defect was observed
  by eye on this VM (no Playwright Chromium or display here); owner eye-check
  is wrapping and contrast of that row in dark and light at 390 px and 1440 px.

## v0.72.0 item 3: Blend second live solver note and workbench row (2027-01-01)

- **UI text change, no new control.** The Volume Processing node note in
  `web/src/app.js` and the existing `Volume processing viewport note (0.70.0)`
  workbench card in `web/src/workbench.js` now say Blend uses the second live
  solver output when the graph has a second Simulation node, and keeps the
  processed volume at the Blend step with one solver. A new `two solvers` row
  (`wb-volume-chain-second`) uses the existing `nodeValueLine` pattern and S2
  HelpText classes; no token, colour, font-size, spacing or radius literal was
  added, and `workbench-shots.mjs` still captures this card per mode, density
  and size (`volume-chain-note`).
- **Defects fixed in this turn (item 3).** No visual defect was observed by eye
  on this VM (no Chromium or display here); owner eye-check is wrapping and
  contrast of the new row in dark and light at 390 px and 1440 px. The
  screenshots live in the `workbench-web-shots` CI artifact.

## v0.72.0 item 5: smoke age channel note and workbench case (2027-01-01)

- **UI text change, no new control.** The web Volume Processing node note in
  `web/src/app.js` no longer says the web fields have no age channel; it says
  the web fields carry smoke age (Blend age switch and target-all remap).
  `web/src/workbench.js` adds the card `Smoke age channel note (0.72.0)` with
  the new note text using the existing `nodeValueLine` pattern; no token,
  colour, font-size, spacing or layout change was made.
- **Workbench coverage.** `web/scripts/workbench-shots.mjs` captures the new
  card as `age-channel-note` for dark/light, comfortable/compact, 1440/390.
- **Defects fixed in this turn.** No visual defect was observed by eye on this
  VM (no Chromium or display); owner eye-check is wrapping and contrast of the
  new card and the updated Volume Processing note in dark and light at 390 px
  and 1440 px. CI `workbench-shots` produces the fresh screenshots.
- **Review fixes (PR #151).** Age advection uses the advected density; web
  Volume Blend Add uses the desktop 120 s age bound; the domain runtime
  composites and picks age and `paint.rs` uploads it in both branches.

## v0.72.0 item 4: mesh rotation rows and workbench case (2027-01-01)

- **New node rows and workbench case.** The Shape mesh panel, Import panel and
  Mesh Import panel add `Rotation x/y/z` rows (degrees, -180..180, about x then
  y then z before the offset), and the web schema adds the same `mesh.rotation`
  rows to Shape, Import and Mesh Import. `Mesh rotation controls (0.72.0)` in
  `web/src/workbench.js` shows the three S2 number fields in default, rotated
  and disabled states with no literal colour, font size, spacing or radius;
  `workbench-shots.mjs` captures it per mode/density/size (`mesh-rotation`).
  No visual defect was observed by eye on this VM (no Playwright Chromium or
  display here); owner eye-check is row wrapping and contrast in dark and light
  at 390 px and 1440 px, plus the rotated mesh overlay on a real GPU.

## v0.73.0 item 3: 64³ volume-processing notice and WebGL 1 extra-AOV note (2027-01-02)

- **Visible notice, no new control.** `web/index.html` adds a second
  `oe-scene-note` paragraph `#volume-limit-notice` under the scene note;
  `web/src/app.js` fills it when a wired Volume Processing chain is skipped
  above 64³ and hides it otherwise. The AOV header note now reads
  "WebGL 1 fallback: shows Render (extra AOVs are WebGL 2 only)" and the AOV
  select title documents the same. No literal colour, font-size, spacing or
  radius was added; existing Spectrum 2 HelpText/scene-note classes are used.
- **Workbench coverage.** `web/src/workbench.js` adds the card
  `Volume limit notice and WebGL 1 AOV fallback note (0.73.0)` with the 72³
  notice, the empty within-limit state and the WebGL 1 note, using the
  existing `oe-scene-note` and `oe-section-note spectrum-HelpText` classes.
  `web/scripts/workbench-shots.mjs` captures it as `volume-limit-notice` per
  mode/density/size.
- **Defects fixed in this turn.** No visual defect was observed by eye on this
  VM (SwiftShader Chromium only, no hardware display); owner eye-check is
  wrapping and contrast of the notice line at 390 px and 1440 px in dark and
  light themes. CI `workbench-shots` produces fresh screenshots.

## v0.73.0 item 2 and item 4: rendering-only changes (2027-01-02)

- Item 2 changes the Render view shader (blue-band square) and the preset
  regression check; it adds no UI control, text, colour, font, spacing or
  layout. Before/after 1440x900 stills at 48³ are recorded in
  `docs/measurements/v0.73.0-item2-{before,after}-*.png`.
- Item 4 changes the WebGL 2 Six Point AOV background to opaque black and adds
  runtime byte counts to the Mesh Import node status line
  (`web/src/app.js`, existing `oe-mesh-view-status` class, no new style). No
  new control or token; owner eye-check is the updated status line wrapping
  and the Six Point AOV on hardware.


## v0.74.0 item 2a: WebGL 1 Pressure and Six Point AOVs (2027-01-02)

- **Visible note change, no new control.** The AOV header note is now set per
  API and pass by `aovNoteText` in `web/src/app.js`: `WebGL 1 pass, desktop
  names and values from 8-bit field atlases` for the four base views and for
  Pressure/Six Point, and `WebGL 1 fallback: shows Render for <name> (Pressure
  and Six Point work on WebGL 1; other extra AOVs need WebGL 2)` for the other
  seven extra passes. The AOV select title and status dialog text match. No
  literal colour, font size, spacing step or radius was added; the note uses
  the existing `oe-aov-note` class and tokens.
- **Workbench coverage.** The existing card `Volume limit notice and WebGL 1
  AOV fallback note (0.73.0)` now shows the WebGL 1 Pressure/Six Point pass note
  and the updated fallback note; workbench-shots still captures it as
  `volume-limit-notice` in dark/light, comfortable/compact, 1440x900 and
  390x844.
- **Visual check.** Fresh 1440 and 390 wide dark and light screenshots are in
  `docs/measurements/v0.74.0-item2a-*.png`; checked for wrapping and contrast
  by eye in SwiftShader Chromium. No layout overflow or unstyled default was
  seen in the notice card or AOV panel. Owner eye-check remains for the real
  hardware GPU look of Pressure/Six Point on WebGL 1.

## v0.74.0 item 2b: volume-processing cost at 72³, 96³ and 128³ (2027-01-02)

- **Notice text updated, no new control.** `web/src/app.js` keeps the existing
  `#volume-limit-notice` Spectrum 2 `oe-scene-note` paragraph; it now names
  the measured 128³ software-GL cost (worker pass 6,022 ms, rendered frame
  14,480 ms) and points at `docs/measurements/v0.74.0-item2b.md`. The AOV
  note and layout are unchanged; no literal colour, font size, spacing or
  radius was added.
- **Workbench coverage.** The existing card `Volume limit notice and WebGL 1
  AOV fallback note (0.73.0)` in `web/src/workbench.js` carries the updated
  72³ notice text. `web/scripts/workbench-shots.mjs` still captures it as
  `volume-limit-notice` per mode/density/size.
- **Visual check.** Fresh 1440x900 and 390x844 dark/light captures of the
  `volume-limit-notice` card are in
  `docs/measurements/v0.74.0-item2b-{dark,light}-{1440x900,390x844}.png`.
  The notice wraps inside the card at 390 px and stays readable in both
  themes; the fixed side rail is unchanged. No visual defect was observed.
