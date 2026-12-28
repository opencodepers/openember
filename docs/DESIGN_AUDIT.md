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
