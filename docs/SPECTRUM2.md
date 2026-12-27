# OpenEmber on Adobe Spectrum 2

OpenEmber Web and the OpenEmber desktop app (`crates/openember-ui`) are both
drawn from one official Adobe token source. No colour, size or spacing value is
typed by hand in the web styles or the JS styles, and the desktop skin reads
only the generated Rust token module.

## Token package

| What | Value |
| --- | --- |
| Package | `@adobe/spectrum-tokens` (Spectrum 2 line, Apache-2.0) |
| Pinned version | **15.9.1** (published 2026-11-22) |
| Vendored input | `design/spectrum-tokens/src/*.json` (91 files), `LICENSE`, `PIN.json` |
| Tokens read | **2,724** (707 colour-set incl. alias chains, 980 scale-set, 1,037 base) |
| Generator | `design/gen-spectrum2.mjs` (`node design/gen-spectrum2.mjs`, `--check` for CI) |
| Generated web layer | `web/vendor/spectrum2.css` — 6,212 lines, 2,793 distinct `--spectrum-*` custom properties (6,167 declarations) |
| Generated Rust layer | `crates/openember-ui/src/spectrum_tokens.rs` — 232 KB; `TOKEN_VERSION = "15.9.1"`, `TOKEN_COUNT = 2724` |

Rust module counts: `dark` 705, `light` 705, `base_color` 104, `desktop` 980,
`mobile` 980, `base_number` 678, `text` 14, `motion` 7.

**Motion:** `@adobe/spectrum-tokens` 15.9.1 has no motion tokens (the design
data has none either), so the motion values come from the pinned
`@react-spectrum/s2` 1.9.0 package: durations 0.13 / 0.15 / 0.2 / 0.3 s and
easing `cubic-bezier(0.45, 0, 0.4, 1)`, `cubic-bezier(0, 0, 0.4, 1)`,
`cubic-bezier(0.5, 0, 1, 1)`. They are emitted as `--spectrum-motion-*` in the
CSS and as `spectrum_tokens::motion` in Rust.

**What the generated CSS holds**

- `:root` — base tokens; `:root, [data-color-mode="light"]` and
  `[data-color-mode="dark"]`, plus `@media (prefers-color-scheme: dark)` for
  `data-color-mode="auto"` — every semantic colour token (accent, neutral,
  negative, informative, notice, positive; background base / layer-1 /
  layer-2; border; text; focus indicator; disabled; visual colours);
- `:root, [data-spectrum-scale="desktop"]` and the mobile scale at
  `max-width: 640px` or `[data-spectrum-scale="mobile"]` — spacing,
  typography sizes and line heights, component heights, track and handle
  sizes, radii;
- composite typography tokens are expanded (`-font-size`, `-line-height`, …);
- the font stack: `adobe-clean`, then `Source Sans 3`, then `Inter`.

**Fonts.** Adobe Clean is Adobe's licensed font and is not copied. The S2 font
stack lists `Adobe Clean` first and uses it where the machine has it. Bundled
free fonts (SIL OFL 1.1, in `web/vendor/fonts/` with their `*-OFL.txt` files):
**Source Sans 3** 6.0.1 (variable, latin), **Inter** 6.0.1 (fallback), **Source
Code Pro** 6.0.2 (code). On a machine without Adobe Clean, **Source Sans 3
draws the body and UI text**; Inter draws Latin text only if Source Sans 3 is
missing; code uses Source Code Pro.

## Web: generated CSS plus spec-built components (not Gen2 SWC)

We generate one CSS token stylesheet from `@adobe/spectrum-tokens` and build
each control to the S2 component spec. Reason: the Spectrum Web Components Gen2
package (`@adobe/spectrum-wc`) is still `2.0.0-beta.8` (not stable), and
`@react-spectrum/s2` 1.9.0 is React and needs a build step. The page is a plain
ES-module wasm page with no build server, so a generated CSS layer plus S2
markup and classes is the fit. Sources read for component states and sizing:
s2.spectrum.adobe.com component specs and the compiled S2 CSS in
`@react-spectrum/s2` 1.9.0 (focus ring 2 px thick, 2 px gap; heights 24 px
size S / 32 px size M desktop, 30 / 40 px mobile; slider track 4 px, handle
16 px; switch 26×16; checkbox box 16 px).

No Primer file remains: `web/vendor/primer*.css` is deleted, `index.html` loads
`vendor/spectrum2.css`, `vendor/fonts.css`, `src/app.css`, and no Primer class
or `--color-*` token is left in the page, `app.css` or `app.js`.

### Every control and its Spectrum 2 component

| Control in OpenEmber | S2 component | Classes | S2 states | Where |
| --- | --- | --- | --- | --- |
| Play, Reset, Add key / Update key, Remove key, Loop in / out, Clear loop, Reset zoom, Reset handles, Copy, Paste, Download PNG / flipbook, Record clip, Save .ember, Close (dialog) | Button | `spectrum-Button` + `--fill --accent` or `--secondary`, `--sizeS` / `--sizeM` | default, hover, down, keyboard focus, disabled | top bar dialogs, timeline, curve editor |
| Open, Export, Status, theme, Add Emitter, Delete, Fit, Undo, Redo, zoom +/−, Curves, key ticks and key markers, dialog close X | ActionButton | `spectrum-ActionButton --sizeS` (`--quiet` for icon-only) | default, hover, down, focus, disabled, selected | top bar, graph toolbar, viewport, timeline, dialogs |
| Exposure, Emission strength, Smoke absorption, Scatter amount, Ambient light, Gamma, every property slider, timeline scrub | Slider | `spectrum-Slider spectrum-Slider--sizeM`, `spectrum-Slider-input` (track 4 px, accent fill, 16 px round handle) | default, hover, down, focus, disabled | details panel, timeline |
| Number field beside every slider, timeline Value / Frame, key list frame / value, snap step | NumberField | `spectrum-NumberField --sizeS`, `spectrum-NumberField-input` | default, hover, focus, disabled | details panel, timeline, curve editor |
| Preset, Render quality, simulation node, timeline parameter, interpolation, export size / stride / clip length | Picker | `spectrum-Picker --sizeS/--sizeM`, `spectrum-Picker-input` | default, hover, focus, disabled | context row, details panel, timeline, export dialog |
| Parameters / Node graph (mobile), Render / Density / Temperature / Velocity | Tabs | `spectrum-Tabs`, `spectrum-Tabs-item` (`is-active`, `aria-selected`) | default, hover, selected, focus | column header, viewport tab strip |
| Property row toggles and any boolean property | Switch | `spectrum-Switch`, `-input` (`role="switch"`), `-control`, `-track`, `-label` | off, on, hover, focus, disabled | details panel |
| Snap in the curve editor | Checkbox | `spectrum-Checkbox`, `-input`, `-box`, `-label` | off, on, hover, focus, disabled | curve editor |
| Property groups (LOOK, …) | Disclosure | `spectrum-Disclosure`, `spectrum-Disclosure-title` (`aria-expanded`, click / Enter / Space folds the group) | expanded, collapsed, focus | details panel |
| Version, commit, date, Web build, WebGL 2 / fallback badges | Badge | `spectrum-Badge --sizeS` + `--accent` / `--neutral` / `--notice` / `--positive` / `--negative` | static | top bar, Status dialog |
| "Loaded …" message | Toast | `spectrum-Toast` (`is-error` for failures) | default, error | page |
| Banner (WebGL 1 fallback) and action messages | InLineAlert | `spectrum-InLineAlert` + `--notice` / `--positive` / `--negative` | notice, positive, negative | banner, dialogs |
| Source, Roadmap, Desktop downloads, brand link, status link | Link | `spectrum-Link` (`--secondary`, `--quiet`, `--sizeS`) | default, hover, focus | top bar, footer, banner |
| Curve editor right-click menu | Menu | `spectrum-Menu`, `spectrum-Menu-item` | default, hover, disabled, current | curve editor |
| Export dialog, Status dialog, Preferences-style dialogs | Dialog | `spectrum-Dialog` (title bar + close X, sections, footer buttons right) | open, focus, disabled | page |
| Tooltips (title text on quiet icon buttons and hints) | Tooltip | `spectrum-Tooltip` styles | default | native title / tooltip style |
| Field labels, help text, headings | FieldLabel, HelpText, Heading | `spectrum-FieldLabel`, `spectrum-HelpText`, `spectrum-Heading` | — | everywhere |
| Scrollbars, focus ring | S2 scrollbar + focus ring tokens | 2 px indicator, 2 px gap, `--spectrum-focus-indicator-color` | `:focus-visible` on every control | everywhere |

### S2 components OpenEmber does not use (honest list)

OpenEmber has no such control yet, so these are not styled: **TextField**
(there is no free-text field on the page; every value is a number field or a
picker), ComboBox, SearchField, TagGroup / Tag, ColorArea, ColorSlider,
ColorField, ColorSwatch (the two colour wells are native `input type="color"`
elements styled as S2 swatches), RangeSlider, ProgressBar, ProgressCircle,
Meter, Avatar, Card, Table, TreeView, SideNavigation, Breadcrumbs,
Accordion, Calendar, DatePicker, Coachmark, ContextualHelp, Divider,
FloatingActionButton, IllustratedMessage, LogicButton, OpacityCheckerboard,
Ratchet, StatusLight, Steplist, Tabs (vertical), InFieldProgressBar.

## Desktop (`crates/openember-ui`)

- `crates/openember-ui/src/spectrum_tokens.rs` is generated from the same token
  JSON (`design/gen-spectrum2.mjs`): `dark` / `light` semantic colours,
  `base_color`, `desktop` / `mobile` scales (spacing, component sizes, radii,
  typography sizes and line heights), `base_number` (border widths, weights,
  opacity), `text`, `motion` (durations and easing).
- `crates/openember-ui/src/spectrum.rs` draws the skin from those tokens only
  (the old `primer.rs` and the `adopt.rs` remap are deleted, and the
  `opencodepers-ui` dependency is removed).
- `Theme::Spectrum2` is the default theme; `theme.rs` and `theme_style.rs` map
  S2 roles (background layers, borders, content, accent, negative, focus ring).
- Widgets rebuilt to S2: buttons and quiet icon buttons (size S/M, fill accent
  / secondary / quiet), sliders (4 px rail, 24 px row, round handle), number
  fields, pickers, tabs (accent underline), switches (26×16), tooltips,
  sections, checkboxes, scrollbars, focus rings (2 px + 2 px gap) and dialogs
  (Preferences: title bar with close X, sections, sliders with value boxes,
  segmented choices, Reset / Cancel / Confirm footer at the bottom right).
- Captures: `assets/screenshots/ui_spectrum2_dark_1440x900.png`,
  `ui_spectrum2_light_1440x900.png` (Preferences dialog open),
  `ui_spectrum2_{dark,light}_1600x1200.png`,
  `ui_spectrum2_preferences_dark_900x600.png`.

## Checks that enforce this

1. `node web/scripts/check-spectrum.mjs` (CI step **Spectrum 2 static check**,
   runs before the browser check):
   - fails if `web/vendor/spectrum2.css` or `crates/openember-ui/src/spectrum_tokens.rs`
     differ from the generator output (`gen-spectrum2.mjs --check`);
   - fails on any Primer class, Primer stylesheet, Primer token (`--color-*`)
     or the word Primer in `index.html`, `app.css`, `app.js`;
   - fails on a hard-coded colour (hex, `rgb()`, `hsl()`, named colour), font
     size or spacing length in `app.css`, in `style="…"` attributes in
     `index.html`, or in the JS styles (`.style.*`, inline style strings,
     canvas `ctx.font`, and any colour literal anywhere in `app.js`);
   - fails on any `button`, `select`, `input` or `a` in `index.html` without a
     `spectrum-…` component class.
2. `web/scripts/check-web.mjs` (CI **Browser check**) scans every visible
   interactive control at runtime and fails if one has no `spectrum-…` class:
   desktop page 61 controls, Export dialog 70, Status dialog 65, phone page 36,
   phone Export dialog 67, phone curve editor 69 — all pass.
3. Desktop: `cargo test -p openember-ui` (theme tests check the S2 dark/light
   roles and token counts).

## Gallery

- `docs/spectrum2-gallery.html` is a static showcase page (loads the generated
  token layer, the font faces and `web/src/app.css`) that draws every S2
  component in a dark and a light frame.
- Rendered gallery: `docs/measurements/gallery-dark.png`,
  `docs/measurements/gallery-light.png`.
- Screenshots, dark and light, 1440 and 390, before and after:
  `docs/measurements/before-web-{1440,390}-{dark,light}.png` (Primer build,
  live 0.48.0-web.1) and `docs/measurements/after-web-{1440,390}-{dark,light}.png`
  (Spectrum 2 build). Desktop: `assets/screenshots/ui_spectrum2_*`.
- Findings and fixes: [DESIGN_AUDIT.md](DESIGN_AUDIT.md).
