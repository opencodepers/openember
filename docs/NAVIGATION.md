# Navigation and keyboard parity (v0.42.0)

Version 0.42.0 closes the remaining navigation and keyboard parity rows: the
node tree, the minimap, the Node Details search and key filter, the three
palettes, and the `graph tree` command. Every control uses Primer components
and Octicons only; no typed glyphs or emoji are drawn.

## Node Graph tree

The Node Graph panel has a collapsible tree of every node on its left side.
The toolbar button with the `list-unordered` Octicon toggles it, and **Ctrl+B**
does the same. The rows mirror the EmberGen
grouping in six sections, in this order:

1. **Emit** (emitters, shapes, material imports)
2. **Forces**
3. **Colliders** (colliders and volume masks)
4. **Sim** (simulation, modulators, oscillators and volume processing)
5. **Render**
6. **Output** (render node)

Each section header shows a `chevron-down` or `chevron-right` Octicon and its
node count; click a header to fold or unfold that section. Feeder nodes (the
inputs wired into a node) sit under their parent as indented italic rows, so a
section can show the shared upstream node more than once while the count stays
the node count of that section.

The `filter` field above the list filters rows by part of a node name. A
matching node keeps its own row and its feeder rows, and a feeder of a matching
node stays visible under its parent.

Click a row to select that node and frame it in the main graph. Shift-click
adds or removes one node from the selection. The current selection is shown
with the accent-coloured `dot-fill` Octicon and stronger text; other rows use
`dot`. The tree is rebuilt from the document every frame, so nodes that are
added, wired, moved or deleted show at once, while the scroll offset and the
folded sections are kept in the panel state. The list is a scrolling list, so
a graph of 200+ nodes stays usable.

## Node Graph minimap

The minimap sits in the corner of the Node Graph panel when it is open. It
draws the whole graph in a small box with one dot per node, the selected nodes
accented, and a viewport rectangle marking the part of the graph that the main
graph currently shows. The rectangle updates while nodes move and while the
main view pans or zooms.

Click anywhere in the minimap to centre the view on that graph point, or drag
inside it to move the view; dragging keeps the zoom. The toolbar button with
the `apps` Octicon toggles the minimap, and the choice is saved in Preferences
(`show_minimap`, default on) so it is remembered between runs. The Preferences
window has the matching **Node Graph minimap** row with the **Show the minimap
in the graph corner** checkbox.

## Node Details search, key filter and reset / randomize

The Node Details panel has two toolbar icons to the right of the search field:

- `key` opens the key filter: **All rows**, **Hide default values**, **Pinned
  rows**, **Animated rows**. All rows is the default and shows every row.
  Hide default values hides rows with no key, no modulation and no explicit
  override state (pinned, timeline or modulated). Pinned rows shows only rows
  with an explicit Pinned state. Animated rows shows keyed, timeline or
  modulated rows. **Ctrl+K** toggles between All rows and Animated rows. The
  active filter is shown with the accent colour on the icon.
- `ellipsis` opens the reset / randomize menu: **Reset this row**, **Reset
  this tab**, **Reset every tab**, then **Randomize this row**, **Randomize
  this tab**, **Randomize every tab**.

The search field filters parameter rows live across **all tabs** of the
selected node, not only the tab in front. Rows are still editable, and the
override state chips and their per-row menu keep working while filtered. A
reset or randomize action on this row, this tab or every tab snapshots the
document once and writes one undo step (`Ctrl+Z` returns the whole change).
Per-row override states survive filtering because the filter only chooses
which rows draw; it never changes row state.

## Palettes

All three palettes are UI only and use Octicons on every row. **Up / Down**
move the selection, **Enter** runs it, **Esc** closes it, and a click runs a
row. A query with several words requires each word as a substring of the row
text; one word also matches as a subsequence (`frm` finds **Frame all**).

- **Command palette — Ctrl+Return.** Lists every application command from the
  single keymap table, with its Octicon, its section and its current shortcut
  at the right. Search reads the name, the section and the purpose text.
  Recent commands appear first, newest first, then matches by score.
- **Parameter palette — Ctrl+P.** Lists every parameter of the **selected
  node only**, grouped and labelled as in Node Details. Search matches the
  parameter name, the node name and the tab. Enter selects the node and
  focuses that parameter row in Node Details, switching to its tab.
- **Project palette — Ctrl+Shift+O.** Lists recent projects and scenes first,
  then recent presets and the rest of the library, with search over title,
  path, tags, description and id. Enter opens the picked project, scene or
  preset.

## CLI and MCP: `graph tree`

The CLI and MCP server share one command table, so both expose `graph tree`:

```sh
openember graph tree <scene|project> [--filter <text>] [--json]
```

The text output lists each section with its node count and one line per node:
name, node type, parent section, parameter count and input node ids. With
`--json` the result is one object with `nodes` (each with `id`, `name`,
`type`, `section`, `parent`, `parents`, `inputs`, `feeds` and `params`),
`sections`, `node_count`, `link_count` and `parameter_count`. `--filter`
keeps nodes whose name contains the text. The MCP tool `graph tree` takes the
same arguments and returns the same JSON structure. Projects (`.ember`), bare
documents and legacy scene files are accepted. The palettes and the tree are
UI only and have no CLI or MCP verbs.

## Tests that prove the rows

- Graph tree ordering, filtering, folded sections and a 210-node model:
  `crates/openember-app/src/graph_tree.rs` tests.
- Minimap viewport mapping, click, drag and zoom maths:
  `crates/openember-app/src/minimap.rs` tests.
- Palette ranking, selected-node parameters, projects and recents:
  `crates/openember-app/src/palette.rs` tests.
- Key filter rows and state survival: `crates/openember-ui/src/details.rs`
  tests and `crates/openember-app/src/node_details.rs` tests.
- Reset / randomize for one row, one tab and every tab as one undo step:
  `crates/openember-app/src/node_details.rs`
  `a_tab_or_every_tab_reset_and_randomize_is_one_undo_step`.
- CLI and MCP `graph tree` parity: `crates/openember-cli/tests/graph_tree.rs`,
  `crates/openember-mcp/tests/stdio.rs` and the shared command table test.
