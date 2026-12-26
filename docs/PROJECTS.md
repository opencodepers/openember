# Projects and the Project Manager (0.35.0)

OpenEmber opens two file forms:

- **`.ember` projects** — the whole document: graph, parameters, look, export
  window, timeline and metadata. Written by `Project` in `openember-graph`.
- **`.json` scenes** — the legacy scene JSON form. A file counts as a scene
  when its content parses as a scene; the app opens it and saves it back as
  JSON. A preset stored as `.json` (for example a saved preset in the library
  folder) is also a scene when it is pure scene JSON, and as a project when it
  carries the project envelope.

Both forms appear in the Project Manager, the recent list and the CLI/MCP
project commands. The file extension alone does not pick the reader: the app
tries the project envelope first and falls back to the scene reader.

## Project Manager window

Open it with **File → Project Manager…** or **Ctrl+Shift+O** (Open recent). The
window is a Primer dialog in the light and dark themes, drawn with Octicon
icons and text.

- **Recent list** — one card per recent file, newest first, with a rendered
  16:9 thumbnail (320 × 180 from the document's preview render), the project
  name, and a line with `size · kind · modified YYYY-MM-DD`. The kind is
  `project` for `.ember` and `scene` for `.json`. A missing file stays in the
  list with a Remove button instead of failing.
- **Search** — filters the cards by name or path as you type.
- **Toolbar** — New, Open…, Save, Save As…, with the same actions as the
  hotkeys. New starts a fresh document; Open shows the file dialog; Save writes
  the current file or asks for a path; Save As writes to a new path.
- **Per card** — Open, Rename, Duplicate and Delete. Rename opens a small name
  row on the window and rewrites the file with the new name in its metadata.
  Duplicate copies the file to `<name> copy.<ext>` (or the next free number)
  and adds it to the list. Delete asks for confirmation on the card before
  removing the file and its recent entry.
- **Empty states** — no recents or no search result shows an Octicon `repo`
  mark and a one-line hint.

The recent list is saved to `recents.json` in the OpenEmber data folder
(`$XDG_DATA_HOME/openember`, else `~/.local/share/openember`; on Windows
`%APPDATA%\openember`, on macOS `~/Library/Application Support/openember`).
It survives restarts. Opening a file from the Open dialog, the Project palette
or a preset load also puts it at the top of the list.

Thumbnail rendering runs on a small worker pool in the app and caches one PNG
per file path under the data folder; the Project Manager shows a placeholder
until a thumbnail is ready. Headless UI captures warm the thumbnails for the
seeded recent list before taking the picture.

## Preset library window

The library window lists every built-in preset and every shipped example in one
list — the files under `assets/samples/*.ember` and `assets/examples/` are read
at startup and are the single source of truth. Nothing is duplicated or forked
into a second list.

- Each card has a thumbnail rendered from that preset, the name, a one-line
  description and a folder label (`built-in`, the example folder, `saved`, or
  `presets / folder`).
- The filter row searches by name, description and tag and filters by source:
  All, Built-in, Examples, Saved. Resolution and tag information come from the
  preset itself.
- One click on a card (or its Open action) loads it into the current document
  as one undo step. Built-ins come from the compiled preset table; examples
  and saved presets are read from their files, so editing a file changes the
  card without touching code.

## Hotkeys and undo

Save, Save As, Open, New, Open recent, Undo and Redo use the EmberGen keys; the
full table is in [HOTKEYS.md](HOTKEYS.md). Undo and redo cover whole documents:
parameter edits, node add/remove/connect and preset loads. A slider drag is
grouped into one step: the document before the drag is recorded when the drag
starts and the step is committed once when it ends. The graph-only undo history
in `.ember` files is still written by the project file format.

## Headless CLI and MCP

The same verbs work without a window:

```sh
openember-cli preset load "Campfire Night" --out campfire.ember --json
openember-cli open campfire.ember --json
openember-cli save campfire.ember --out campfire.json --json
openember-cli recent list --json
```

- `preset load <name> [--out file.ember]` finds a built-in preset, sample or
  shipped example by id, title, file stem or slug (case does not matter),
  opens it through the same library lookup the UI card uses, saves it and adds
  it to the recent list.
- `open <path>` reads a `.ember` project or `.json` scene, prints its name,
  kind, node count and size, and touches the recent list.
- `save <path> [--out path]` writes a project or scene in place or to another
  path; the extension picks the form, and `.ember` carries the full project.
- `recent list` prints the recent list with name, path, kind, size and modified
  date. All four take `--json`.

The MCP server exposes the same names (`preset load`, `open`, `save`,
`recent list`) as tools built from the shared command table, so a headless
agent call and a shell call run the same code. See [AI.md](AI.md) for the tool
reference.
