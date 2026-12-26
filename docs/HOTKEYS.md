# OpenEmber hotkeys (0.40.0)

Every key lives in one place, `Command::default_binding` in
`crates/openember-app/src/shortcuts.rs`. The Edit → Keybindings… window edits
the same table, and **Ctrl+/** (Edit → Hotkeys…) opens a small read-only help
dialog drawn with Octicons and text (no typed glyphs). The list below is the
default map; a rebound key replaces the default.

Modifier names: `Ctrl` is Control on Windows/Linux and Command on macOS;
`Shift` is Shift. `8`, `2`, `4`, `6` mean the numeric keypad digits; `1`, `3`,
`7`, `9` are the top-row digits unless noted.

## Project

| Action | Key | What it does |
| --- | --- | --- |
| New project | Ctrl+N | Start a new project |
| Open project | Ctrl+O | Open a `.ember` project or `.json` scene |
| Open recent | Ctrl+Shift+O | Open the Project Manager with recent files |
| Save project | Ctrl+S | Save the project, with every setting in it |
| Save project as | Ctrl+Shift+S | Save the project to another file |
| Export project | Ctrl+E | Open the export window for this project |

## Edit

| Action | Key | What it does |
| --- | --- | --- |
| Undo | Ctrl+Z | Undo the last document change (parameter edit, node change or preset load) |
| Redo | Ctrl+Y | Redo the last undone change |
| Redo (second key) | Ctrl+Shift+Z | Redo the last undone change |
| Delete | Delete | Delete the selected nodes |
| Delete (Backspace) | Backspace | Delete the selected nodes |
| Hotkey help | Ctrl+/ | Show the small hotkey help dialog |
| Performance profiler | J | Toggle the Performance panel and start or stop a capture |
| Quit | Ctrl+Q | Close OpenEmber |

## Timeline

| Action | Key | What it does |
| --- | --- | --- |
| Play / Pause | Space | Play or pause the simulation timeline |
| Reset | R | Jump back to frame zero |
| Next frame | Z | Step the simulation one frame |
| Previous key | Left | Jump to the previous keyframe |
| Next key | Right | Jump to the next keyframe |
| Add keyframe | K | Key the selected timeline parameter on the current frame |
| Toggle loop | L | Loop the playback range |
| Frames / seconds | Shift+F | Switch the timeline between frames and seconds |
| Scrub to start | Home | Jump the playhead to the first frame |
| Scrub to end | End | Jump the playhead to the last frame |
| Toggle curve editor | ` | Open or close the curve editor |

### Timeline and curve editor mouse controls

| Where | Control | What it does |
| --- | --- | --- |
| Timeline ruler or lane | Click or drag | Scrub the playhead; snapped to whole frames (or the snap step) when Snap is on |
| Timeline ruler marks | Drag loop in/out mark | Move the loop area edge, snapped like the playhead |
| Timeline tracks | Ctrl+wheel | Zoom the timeline and curve editor around the pointer |
| Timeline tracks | Wheel or Shift+wheel | Pan the timeline and curve editor |
| Timeline view row | Fit keys / Reset zoom | Frame every key, or show the whole range again |
| Timeline transport row | Maximize | Make the timeline panel fullscreen, or restore it |
| Curve editor row | Drag a key diamond | Change the key's frame (X) and value (Y) |
| Curve editor row | Drag a round Bezier handle | Change the handle's frame and value offsets |
| Curve editor row | Right-click | Add key here, add key at playhead, delete key, set interpolation, reset Bezier handles or fit view |
| Key list | Frame, value, interpolation fields | Edit that key in place |
| Key list | Jump button | Move the playhead to the key's frame and select it |
| Key list | Delete (`x`) | Remove that key |

## Viewport

| Action | Key | What it does |
| --- | --- | --- |
| Unlit | U | Draw the volume without lighting |
| Simulation | M | Show the simulated density |
| Bounds | B | Show the bounds of the simulation |
| Grid | G | Show the floor grid under the volume |
| Wireframe | W | Show the voxel mask wireframe |
| AOV pass | A | Cycle the viewport render pass |
| Shapes | H | Show the shape outlines |
| Particles | P | Show the particle puffs in the viewport |
| Backplates | Shift+B | Show the backplate images |
| Manipulators | Shift+Q | Show the transform gizmos |
| Move | Shift+8 | Switch to the move tool |
| Rotate | Shift+9 | Switch to the rotate tool |
| Scale | Shift+0 | Switch to the scale tool |
| Low quality | Ctrl+1 | Render at low quality |
| Medium quality | Ctrl+2 | Render at medium quality |
| High quality | Ctrl+3 | Render at high quality |

## Camera

| Action | Key | What it does |
| --- | --- | --- |
| Focus active shape | T | Focus the active shape in the camera |
| Frame all | Shift+T | Frame the whole simulation box |
| Front view | 1 | Look at the scene from the front |
| Right view | 3 | Look at the scene from the right |
| Top view | 7 | Look at the scene from the top |
| Orbit up | 8 | Orbit the camera up |
| Orbit down | 2 | Orbit the camera down |
| Orbit left | 4 | Orbit the camera left |
| Orbit right | 6 | Orbit the camera right |
| Pan up | Ctrl+Shift+8 | Pan the camera up |
| Pan down | Ctrl+Shift+2 | Pan the camera down |
| Pan left | Ctrl+Shift+4 | Pan the camera left |
| Pan right | Ctrl+Shift+6 | Pan the camera right |
| Zoom in | + | Zoom the camera in |
| Zoom out | - | Zoom the camera out |
| Roll | 9 | Roll the camera |

## Node graph

| Action | Key | What it does |
| --- | --- | --- |
| Frame / fit node graph | F | Fit the node graph to the panel |
| Search the node graph | Ctrl+F | Put the cursor in the node graph search |
| Add node | Shift+A | Open the add-node menu in the graph |
| Group nodes | Ctrl+G | Select linked nodes and frame them |
| Toggle the node tree | Ctrl+B | Show or hide the node tree |
| Search the node details | Ctrl+Shift+F | Put the cursor in the node details search |
| Keyed rows only | Ctrl+K | Show only the keyed rows in the node details |
| Pin / unpin selected parameter | Ctrl+Shift+K | Toggle the last clicked Node Details row between Pinned and None |
| Randomize seeds | Ctrl+Shift+R | Randomize the seeds of every node |
| Create note | Ctrl+H | Add a note to the node graph |
| Command palette | Ctrl+Enter | Search and run any command |
| Parameter palette | Ctrl+P | Search a parameter on any node |
| Project palette | Ctrl+Shift+P | Search and open a preset |

## Undo and redo

Undo and redo move whole documents: parameter edits, node add, remove and
connect, preset loads, timeline key drags, Bezier handle drags, key list edits
and curve editor menu actions. A slider drag is one step: the document before
the drag is recorded when the drag starts, and the step commits once when the
mouse or key is released. The same gesture wrapper covers timeline, curve
editor and key list changes, so a key or handle drag is one step and a menu
click or field commit is one step. A single click on a control is also one
step. Loading a
preset from the library or Project palette records the previous document as one
step. Edit → Undo/Redo and the Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z keys call the same
actions.

The help dialog (Ctrl+/, or Edit → Hotkeys…) lists the project, edit and graph
keys in a small Primer window with an Octicon key icon, a close button and a
note that the full list is in Edit → Keybindings.
