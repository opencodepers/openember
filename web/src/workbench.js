// OpenEmber workbench: renders every primitive in every state from the
// generated tokens. No colours, sizes or spacing live here; classes only.
import { ICONS } from "./icons.js";
(function () {
  "use strict";
  const root = document.getElementById("workbench");

  function el(tag, cls, text) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  // One state row: a state label and the specimen in that state.
  function row(state, ...nodes) {
    const line = el("div", "oe-row");
    line.appendChild(el("span", "oe-state", state));
    for (const n of nodes) line.appendChild(typeof n === "string" ? el("span", "oe-wb-note", n) : n);
    return line;
  }

  function button(label, cls, attrs) {
    const b = el("button", "oe-btn" + (cls ? " " + cls : ""), label);
    b.type = "button";
    for (const [k, v] of Object.entries(attrs || {})) b.setAttribute(k, v);
    return b;
  }

  function card(title, ...children) {
    const c = el("section", "oe-card");
    c.appendChild(el("h2", null, title));
    for (const child of children) c.appendChild(typeof child === "string" ? el("span", "oe-wb-note", child) : child);
    return c;
  }

  const specs = [];

  specs.push(card("Button",
    row("default", button("Render"), button("Accent", "oe-btn--accent"), button("Quiet", "oe-btn--quiet")),
    row("hover, active", button("Hover (track)"), button("Negative", "oe-btn--negative")),
    row("focus", button("Focused (tab to me)")),
    row("disabled", button("Disabled", null, { disabled: "" })),
    row("error", button("Retry export", "oe-btn--error")),
    row("long label", button("Export every render pass as a VDB sequence with the current settings"))
  ));

  specs.push(card("Icon button and badge",
    row("default", button("\u2022", "oe-btn--icon"), button("\u25A0", "oe-btn--icon", { "aria-label": "Stop" }), button("\u21BB", "oe-btn--icon", { disabled: "" })),
    row("badges", el("span", "oe-badge", "neutral"), el("span", "oe-badge oe-badge--accent", "0.56.0"), el("span", "oe-badge oe-badge--positive", "done"), el("span", "oe-badge oe-badge--notice", "notice"), el("span", "oe-badge oe-badge--negative", "failed"), el("span", "oe-badge oe-badge--info", "info"))
  ));

  const tabs = el("div", "oe-tabs");
  tabs.setAttribute("role", "tablist");
  for (const [label, sel, dis] of [["Properties", true], ["Stats", false], ["Disabled", false, true]]) {
    const t = el("button", "oe-tab", label);
    t.type = "button";
    t.setAttribute("role", "tab");
    t.setAttribute("aria-selected", sel ? "true" : "false");
    if (dis) t.setAttribute("disabled", "");
    tabs.appendChild(t);
  }
  specs.push(card("Tabs", tabs, row("compact", "row height from density tokens")));

  const seg = el("div", "oe-segmented");
  for (const [label, on, dis] of [["Low", false], ["Medium", false], ["High", true], ["Ultra", false], ["Locked", false, true]]) {
    const b = el("button", null, label);
    b.type = "button";
    b.setAttribute("aria-pressed", on ? "true" : "false");
    if (dis) b.setAttribute("disabled", "");
    seg.appendChild(b);
  }
  specs.push(card("Segmented control", seg));

  function field(label, control) {
    const f = el("div", "oe-field");
    f.appendChild(el("label", null, label));
    f.appendChild(control);
    return f;
  }
  const num = el("input", "oe-input oe-input--num");
  num.type = "number"; num.value = "30"; num.setAttribute("aria-label", "Frame");
  const numOff = el("input", "oe-input oe-input--num");
  numOff.type = "number"; numOff.value = "30"; numOff.setAttribute("disabled", "");
  const numErr = el("input", "oe-input oe-input--num oe-input--error");
  numErr.type = "number"; numErr.value = "-4"; numErr.setAttribute("aria-invalid", "true");
  const slider = el("div", "oe-slider");
  const range = el("input"); range.type = "range"; range.min = "0"; range.max = "100"; range.value = "35"; range.setAttribute("aria-label", "Emission");
  slider.appendChild(range); slider.appendChild(num);
  specs.push(card("Number field and slider",
    field("Frame", num),
    field("Disabled", numOff),
    field("Error (range 0-500)", numErr),
    field("Emission", slider)
  ));

  // 0.58.0 flame sheets and smoke column: the new Simulation and Render
  // Settings rows in default, disabled, error and long-label states.
  const sheet = el("input", "oe-input oe-input--num"); sheet.type = "number"; sheet.value = "12"; sheet.setAttribute("aria-label", "Reaction sheet");
  const thick = el("input", "oe-input oe-input--num"); thick.type = "number"; thick.value = "0.14"; thick.setAttribute("aria-label", "Sheet thickness");
  const curlNum = el("input", "oe-input oe-input--num"); curlNum.type = "number"; curlNum.value = "3.2"; curlNum.min = "0"; curlNum.max = "8"; curlNum.step = "0.1"; curlNum.setAttribute("aria-label", "Curl strength (1/s)");
  const curl = el("div", "oe-slider");
  const curlRange = el("input"); curlRange.type = "range"; curlRange.min = "0"; curlRange.max = "8"; curlRange.step = "0.1"; curlRange.value = "3.2"; curlRange.setAttribute("aria-label", "Curl strength (1/s) range");
  curl.appendChild(curlRange); curl.appendChild(curlNum);
  const curlOff = el("input", "oe-input oe-input--num"); curlOff.type = "number"; curlOff.value = "3.2"; curlOff.setAttribute("disabled", ""); curlOff.setAttribute("aria-label", "Curl strength (1/s) (disabled)");
  const curlErr = el("input", "oe-input oe-input--num oe-input--error"); curlErr.type = "number"; curlErr.value = "-4"; curlErr.setAttribute("aria-invalid", "true"); curlErr.setAttribute("aria-label", "Curl strength (1/s) (error)");
  const tear = el("input", "oe-input oe-input--num"); tear.type = "number"; tear.value = "6"; tear.step = "0.5"; tear.setAttribute("aria-label", "Tear threshold (1/s)");
  const lean = el("input", "oe-input oe-input--num"); lean.type = "number"; lean.value = "14"; lean.step = "0.5"; lean.setAttribute("aria-label", "Lean angle (deg)");
  const split = el("input", "oe-input oe-input--num"); split.type = "number"; split.value = "0.9"; split.step = "0.02"; split.setAttribute("aria-label", "Smoke/fire split");
  const absorb = el("input", "oe-input oe-input--num"); absorb.type = "number"; absorb.value = "3"; absorb.setAttribute("aria-label", "Smoke absorption");
  const soot = el("input", "oe-input oe-input--num"); soot.type = "number"; soot.value = "7"; soot.setAttribute("aria-label", "Soot density");
  const sheetOff = el("input", "oe-input oe-input--num"); sheetOff.type = "number"; sheetOff.value = "12"; sheetOff.setAttribute("disabled", ""); sheetOff.setAttribute("aria-label", "Reaction sheet (disabled)");
  const sheetErr = el("input", "oe-input oe-input--num oe-input--error"); sheetErr.type = "number"; sheetErr.value = "-4"; sheetErr.setAttribute("aria-invalid", "true"); sheetErr.setAttribute("aria-label", "Reaction sheet (error)");
  specs.push(card("Flame sheets and smoke",
    field("Reaction sheet", sheet),
    field("Sheet thickness (T)", thick),
    field("Curl strength (1/s)", curl),
    field("Tear threshold (1/s)", tear),
    field("Lean angle (deg)", lean),
    field("Smoke/fire split", split),
    field("Smoke absorption", absorb),
    field("Soot density", soot),
    row("disabled", sheetOff),
    row("error", sheetErr),
    row("disabled", curlOff),
    row("error", curlErr),
    field("Reaction sheet band around ignition plus 0.75, the thickness of the band and the smoke column rows", thick),
    field("Curl and tear run on the desktop GPU solver and on the CPU reference solver; the browser workbench runs the CPU reference solver, and the headless CPU path applies the same terms without a usable GPU adapter.", curl)
  ));

  // 0.59.0 solver speed: Fast projection switch and Pressure tolerance field.
  const tol = el("input", "oe-input oe-input--num"); tol.type = "number"; tol.value = "0.05"; tol.step = "0.005"; tol.setAttribute("aria-label", "Pressure tolerance");
  const tolOff = el("input", "oe-input oe-input--num"); tolOff.type = "number"; tolOff.value = "0.05"; tolOff.setAttribute("disabled", ""); tolOff.setAttribute("aria-label", "Pressure tolerance (disabled)");
  const tolErr = el("input", "oe-input oe-input--num oe-input--error"); tolErr.type = "number"; tolErr.value = "-1"; tolErr.setAttribute("aria-invalid", "true"); tolErr.setAttribute("aria-label", "Pressure tolerance (error)");
  const fastSwitch = (() => { const l = el("label", "oe-switch"); const c = el("input"); c.type = "checkbox"; c.checked = true; c.setAttribute("aria-label", "Fast projection"); l.appendChild(c); l.appendChild(el("span", null, "Fast projection")); return l; })();
  const fastOff = (() => { const l = el("label", "oe-switch"); const c = el("input"); c.type = "checkbox"; c.disabled = true; l.appendChild(c); l.appendChild(el("span", null, "Off (disabled)")); return l; })();
  specs.push(card("Fast projection",
    row("on", fastSwitch, fastOff),
    field("Pressure tolerance", tol),
    row("disabled", tolOff),
    row("error", tolErr),
    field("Largest pressure residual that stops the fast projection and multi-cycle solve, in grid divergence units", tol.cloneNode(true))
  ));

  const text = el("input", "oe-input");
  text.type = "text"; text.placeholder = "filter rows"; text.setAttribute("aria-label", "Filter");
  const textErr = el("input", "oe-input oe-input--error");
  textErr.type = "text"; textErr.value = "not a number"; textErr.setAttribute("aria-label", "Search");
  const picker = el("select", "oe-input");
  for (const o of ["Combined", "Density", "Temperature"]) picker.appendChild(el("option", null, o));
  specs.push(card("Text field, picker, switch, checkbox",
    field("Filter", text),
    field("Error", textErr),
    field("Output", picker),
    row("switch", (() => { const l = el("label", "oe-switch"); const c = el("input"); c.type = "checkbox"; c.checked = true; l.appendChild(c); l.appendChild(el("span", null, "Loop")); return l; })(), (() => { const l = el("label", "oe-switch"); const c = el("input"); c.type = "checkbox"; c.disabled = true; l.appendChild(c); l.appendChild(el("span", null, "Turntable (off)")); return l; })()),
    row("checkbox", (() => { const l = el("label", "oe-switch"); const c = el("input"); c.type = "checkbox"; l.appendChild(c); l.appendChild(el("span", null, "Snap to frame grid")); return l; })())
  ));

  const tip = el("span", "oe-tooltip");
  tip.appendChild(button("Hover or focus me"));
  const bubble = el("span", null, "the full label, never cut by the control");
  bubble.setAttribute("role", "tooltip");
  tip.appendChild(bubble);
  specs.push(card("Tooltip, section, disclosure",
    row("tooltip", tip),
    el("div", "oe-section-h", "TIMING CONTROL"),
    (() => { const d = el("details", "oe-disclosure"); d.open = true; d.appendChild(el("summary", null, "Timing")); d.appendChild(el("div", null, "dt 0.016667 s")); return d; })()
  ));

  const table = el("table", "oe-table");
  const head = el("tr");
  for (const h of ["Pass", "Width", "Samples"]) head.appendChild(el("th", null, h));
  table.appendChild(el("thead")).appendChild(head);
  const body = el("tbody");
  for (const r of [["beauty", "1280", "6"], ["temperature", "1280", "6"], ["density — long pass name cut with ellipsis", "640", "2"]]) {
    const tr = el("tr");
    for (const c of r) tr.appendChild(el("td", null, c));
    body.appendChild(tr);
  }
  table.appendChild(body);
  specs.push(card("Table", table));

  const list = el("ul", "oe-list");
  for (let i = 0; i < 7; i++) { const li = el("li", null, "Key " + (i + 1)); if (i === 1) li.setAttribute("aria-selected", "true"); list.appendChild(li); }
  specs.push(card("Scrollable list", list, row("empty", (() => { const e = el("div", "oe-empty", "No rows match the filter"); return e; })())));

  // Curve editor key list: normal, selected and preset-key rows, with the
  // keyboard focus outline and the path sub-label states.
  const kl = el("table", "oe-key-list");
  const klHead = el("thead");
  const klHeadRow = el("tr");
  for (const title of ["Key", "Frame", "Value", "Interp", "Actions"]) klHeadRow.appendChild(el("th", null, title));
  klHead.appendChild(klHeadRow);
  kl.appendChild(klHead);
  const klBody = el("tbody");
  const klRow = (label, value, selected, preset, disabled) => {
    const tr = el("tr", selected ? "selected" : null);
    if (selected) tr.setAttribute("aria-selected", "true");
    if (!disabled) tr.setAttribute("tabindex", "0");
    const name = el("td", "oe-kl-name", label);
    if (preset) name.appendChild(el("span", "oe-kl-path", "preset.custom.shaft"));
    tr.appendChild(name);
    for (const [cls, val] of [["oe-kl-frame", "30"], ["oe-kl-value", value]]) {
      const td = el("td");
      const span = el("span", "spectrum-NumberField spectrum-NumberField--sizeS");
      const input = el("input", "spectrum-NumberField-input " + cls);
      input.value = val;
      if (disabled) input.setAttribute("disabled", "");
      span.appendChild(input);
      td.appendChild(span);
      tr.appendChild(td);
    }
    const td = el("td");
    const picker = el("span", "spectrum-Picker spectrum-Picker--sizeS");
    const sel = el("select", "spectrum-Picker-input oe-kl-interp");
    for (const kind of ["linear", "smooth", "bezier", "step"]) {
      const o = el("option", null, kind);
      o.value = kind;
      sel.appendChild(o);
    }
    picker.appendChild(sel);
    td.appendChild(picker);
    tr.appendChild(td);
    const actions = el("td", "oe-kl-actions");
    const go = button("Go", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS");
    go.setAttribute("title", "Move the playhead to this key");
    const del = button("", "spectrum-ActionButton spectrum-ActionButton--sizeS spectrum-ActionButton--quiet oe-icon-only");
    del.setAttribute("title", "Delete this key");
    del.setAttribute("aria-label", "Delete key");
    del.innerHTML = `<svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">${ICONS.trash}</svg>`;
    if (disabled) { go.setAttribute("disabled", ""); del.setAttribute("disabled", ""); }
    actions.appendChild(go); actions.appendChild(del);
    tr.appendChild(actions);
    klBody.appendChild(tr);
  };
  klRow("Exposure", "3", false, false);
  klRow("Preset key", "1.25", true, true);
  klRow("Locked render exposure", "0.5", false, false, true);
  kl.appendChild(klBody);
  const klEmpty = el("table", "oe-key-list");
  const klEmptyBody = el("tbody");
  const emptyRow = el("tr");
  const emptyCell = el("td", "oe-kl-empty", "No keys for Preset keys yet. Add a key below or double-click a curve row.");
  emptyCell.colSpan = 5;
  emptyRow.appendChild(emptyCell);
  klEmptyBody.appendChild(emptyRow);
  klEmpty.appendChild(klEmptyBody);
  specs.push(card("Curve editor key list", kl, row("empty", klEmpty), row("default / selected / preset / disabled", "Pointer selects a row; Up/Down moves, Enter jumps, Delete removes. Tab reaches each enabled row and shows the accent focus outline.")));

  // 0.61.0 Volumetric Light rows: the web Node Details controls for a
  // VolumeLight node, shown in default, disabled, error and long-label states.
  function volField(label, value, attrs) {
    const input = el("input", "oe-input oe-input--num");
    input.type = "number"; input.step = "0.01"; input.value = value;
    input.setAttribute("aria-label", label);
    for (const [k, v] of Object.entries(attrs || {})) input.setAttribute(k, v);
    return field(label, input);
  }
  const volOff = el("input", "oe-input oe-input--num"); volOff.type = "number"; volOff.step = "0.01"; volOff.value = "2.5"; volOff.setAttribute("disabled", ""); volOff.setAttribute("aria-label", "Intensity (disabled)");
  const volErr = el("input", "oe-input oe-input--num oe-input--error"); volErr.type = "number"; volErr.step = "0.01"; volErr.value = "20.5"; volErr.setAttribute("aria-invalid", "true"); volErr.setAttribute("aria-label", "Intensity (error)");
  specs.push(card("Volumetric light controls",
    volField("Intensity", "2.5"),
    volField("Falloff", "2"),
    volField("Shadow density", "1"),
    volField("Angle", "35"),
    volField("Position X", "0"),
    row("disabled", volOff),
    row("error (0-20)", volErr),
    volField("Shadow density along the beam between the sample and the light, in metres", "1")
  ));

  // v0.69.0 item 7: the Render Settings light list states the four-light limit,
  // the packed count and the skipped reasons for all desktop light node kinds.
  const volSwitch = el("div", "oe-row-toggle spectrum-Switch");
  const volSwitchLabel = el("label", "spectrum-Switch-label", "Check Point · Point Light");
  volSwitchLabel.htmlFor = "wb-vol-point";
  const volSwitchControl = el("span", "spectrum-Switch-control");
  const volSwitchInput = el("input", "spectrum-Switch-input");
  volSwitchInput.id = "wb-vol-point"; volSwitchInput.type = "checkbox"; volSwitchInput.setAttribute("role", "switch"); volSwitchInput.checked = true;
  volSwitchControl.appendChild(volSwitchInput);
  volSwitchControl.appendChild(el("span", "spectrum-Switch-track"));
  volSwitch.appendChild(volSwitchLabel); volSwitch.appendChild(volSwitchControl);
  const volSwitchOff = el("div", "oe-row-toggle spectrum-Switch");
  const volSwitchOffLabel = el("label", "spectrum-Switch-label", "Check Volume B · directional");
  volSwitchOffLabel.htmlFor = "wb-vol-extra";
  const volSwitchOffControl = el("span", "spectrum-Switch-control");
  const volSwitchOffInput = el("input", "spectrum-Switch-input");
  volSwitchOffInput.id = "wb-vol-extra"; volSwitchOffInput.type = "checkbox"; volSwitchOffInput.setAttribute("role", "switch"); volSwitchOffInput.checked = false; volSwitchOffInput.setAttribute("disabled", "");
  volSwitchOffControl.appendChild(volSwitchOffInput);
  volSwitchOffControl.appendChild(el("span", "spectrum-Switch-track"));
  volSwitchOff.appendChild(volSwitchOffLabel); volSwitchOff.appendChild(volSwitchOffControl);
  specs.push(card("Volume light list: limit and skipped reasons",
    row("packed count", el("p", "oe-section-note spectrum-HelpText oe-volume-lights-limit", "4 of 5 lights packed; 1 skipped because the web shader packs at most four volume lights.")),
    row("skipped reason", el("p", "oe-section-note spectrum-HelpText oe-volume-lights-skipped", "Not packed: Check Fill (ambient light is uniform fill, not a volumetric beam); Check Volume B (four-light limit reached).")),
    row("on", volSwitch),
    row("off and disabled", volSwitchOff)
  ));

  // 0.61.0 density self-shadow controls: the same Spectrum 2 switch and
  // slider markup and shared styles that the Render panel uses.
  const ssSwitch = (id, label, checked, disabled) => {
    const row = el("div", "oe-row-toggle spectrum-Switch");
    const lab = el("label", "spectrum-Switch-label", label);
    lab.setAttribute("for", id);
    const control = el("span", "spectrum-Switch-control");
    const c = el("input", "spectrum-Switch-input");
    c.type = "checkbox"; c.id = id; c.setAttribute("role", "switch");
    c.checked = checked;
    if (disabled) c.disabled = true;
    control.appendChild(c);
    const track = el("span", "spectrum-Switch-track");
    track.setAttribute("aria-hidden", "true");
    control.appendChild(track);
    row.appendChild(lab); row.appendChild(control);
    return row;
  };
  const ssSlider = (id, label, value, min, max, step) => {
    const rowEl = el("div", "oe-row spectrum-Slider spectrum-Slider--sizeM");
    const head = el("div", "oe-row-head");
    const lab = el("label", "spectrum-FieldLabel", label);
    lab.setAttribute("for", id);
    head.appendChild(lab); rowEl.appendChild(head);
    const inputs = el("div", "oe-row-inputs");
    const r = el("input", "oe-range spectrum-Slider-input");
    r.type = "range"; r.id = id; r.min = String(min); r.max = String(max); r.step = String(step); r.value = String(value);
    r.setAttribute("aria-label", label);
    inputs.appendChild(r);
    const nf = el("span", "spectrum-NumberField spectrum-NumberField--sizeS");
    const n = el("input", "spectrum-NumberField-input oe-num");
    n.type = "number"; n.min = String(min); n.max = String(max); n.step = String(step); n.value = String(value);
    n.setAttribute("aria-label", label + " value"); n.setAttribute("inputmode", "numeric");
    nf.appendChild(n); inputs.appendChild(nf);
    rowEl.appendChild(inputs);
    return rowEl;
  };
  const ssErr = el("input", "spectrum-NumberField-input oe-input--error");
  ssErr.type = "number"; ssErr.min = "0"; ssErr.max = "16"; ssErr.value = "24"; ssErr.setAttribute("aria-invalid", "true"); ssErr.setAttribute("aria-label", "Self-shadow steps (error)");
  const ssErrField = el("span", "spectrum-NumberField spectrum-NumberField--sizeS");
  ssErrField.appendChild(ssErr);
  // 0.62.0 particle range export controls: the Export dialog row in default,
  // combined-file and invalid-range states.
  const wbPicker = (id, label, options, value, attrs) => {
    const lab = el("label", "sr-only", label);
    lab.htmlFor = id;
    const span = el("span", "spectrum-Picker spectrum-Picker--sizeS");
    const sel = el("select", "spectrum-Picker-input");
    sel.id = id;
    sel.setAttribute("aria-label", label);
    for (const [v, t] of options) {
      const o = el("option", null, t);
      o.value = v;
      if (v === value) o.selected = true;
      sel.appendChild(o);
    }
    for (const [k, v] of Object.entries(attrs || {})) sel.setAttribute(k, v);
    span.appendChild(sel);
    return [lab, span];
  };
  const wbInput = (id, label, value, type, attrs) => {
    const lab = el("label", "sr-only", label);
    lab.htmlFor = id;
    if (type === "number") {
      const wrap = el("span", "spectrum-NumberField spectrum-NumberField--sizeS");
      const input = el("input", "spectrum-NumberField-input oe-num");
      input.id = id;
      input.type = "number";
      input.value = value;
      input.setAttribute("aria-label", label);
      for (const [k, v] of Object.entries(attrs || {})) input.setAttribute(k, v);
      wrap.appendChild(input);
      return [lab, wrap];
    }
    const input = el("input", "spectrum-Text-input oe-text");
    input.id = id;
    input.type = "text";
    input.value = value;
    input.setAttribute("aria-label", label);
    input.setAttribute("spellcheck", "false");
    input.setAttribute("autocomplete", "off");
    for (const [k, v] of Object.entries(attrs || {})) input.setAttribute(k, v);
    return [lab, input];
  };
  const wbRange = (...kids) => { const r = el("div", "oe-export-controls"); for (const k of kids.flat()) r.appendChild(k); return r; };
  specs.push(card("Particle export range controls",
    row("default",
      wbRange(
        wbPicker("wb-pf-format", "Particle format", [["json", "JSON"], ["csv", "CSV"]], "json"),
        wbPicker("wb-pf-stream", "Particle stream", [["full", "Full stream"], ["points", "Points only"]], "full"),
        wbInput("wb-pf-start", "Particle first frame", "0", "number", { min: "0", step: "1" }),
        wbInput("wb-pf-end", "Particle last frame", "10", "number", { min: "0", step: "1" }),
        wbInput("wb-pf-step", "Particle frame step", "1", "number", { min: "1", step: "1" }),
        wbInput("wb-pf-name", "Particle base name", "particles", "text"),
        wbPicker("wb-pf-one", "Particle one file per frame", [["1", "One file per frame"], ["0", "One combined file"]], "1"),
        wbPicker("wb-pf-spawn", "Particle spawn frame", [["0", "No spawn frame"], ["1", "Spawn frame per particle"]], "0"),
        wbPicker("wb-pf-resume", "Particle resume", [["1", "Resume matching files"], ["0", "Write all files again"]], "1"),
        button("Choose folder", "spectrum-Button spectrum-Button--fill spectrum-Button--accent spectrum-Button--sizeS oe-btn--accent"),
        button("Download range ZIP", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn")
      )),
    row("combined file",
      wbRange(
        wbPicker("wb-pf-one-b", "Particle one file per frame (combined)", [["1", "One file per frame"], ["0", "One combined file"]], "0"),
        wbInput("wb-pf-name-b", "Particle base name (combined)", "sparks", "text")
      )),
    row("error (range 0-4294967295)",
      wbRange(
        wbInput("wb-pf-start-e", "Particle first frame (error)", "4294967296", "number", { "aria-invalid": "true" })
      )),
    row("disabled",
      wbRange(
        wbInput("wb-pf-start-d", "Particle first frame (disabled)", "0", "number", { disabled: "" }),
        button("Choose folder", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn", { disabled: "" })
      ))
  ));

  specs.push(card("VDB export transform controls",
    row("default",
      wbRange(
        wbInput("wb-vdb-scale", "VDB unit scale", "1", "number", { min: "0.001", max: "100", step: "0.01" }),
        wbPicker("wb-vdb-axis", "VDB up axis", [["y", "Y up"], ["z", "Z up"]], "y"),
        button("Download VDB", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn")
      )),
    row("centimetres, Z up",
      wbRange(
        wbInput("wb-vdb-scale-cm", "VDB unit scale (centimetres)", "0.01", "number", { min: "0.001", max: "100", step: "0.01" }),
        wbPicker("wb-vdb-axis-z", "VDB up axis (Z up)", [["y", "Y up"], ["z", "Z up"]], "z")
      )),
    row("error (positive scale)",
      wbRange(
        wbInput("wb-vdb-scale-e", "VDB unit scale (error)", "0", "number", { min: "0.001", max: "100", step: "0.01", "aria-invalid": "true" })
      )),
    row("disabled",
      wbRange(
        wbInput("wb-vdb-scale-d", "VDB unit scale (disabled)", "1", "number", { disabled: "" }),
        wbPicker("wb-vdb-axis-d", "VDB up axis (disabled)", [["y", "Y up"], ["z", "Z up"]], "y", { disabled: "" }),
        button("Download VDB", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn", { disabled: "" })
      ))
  ));

  specs.push(card("VDB import transform controls",
    row("default",
      wbRange(
        wbInput("wb-vdb-import-scale", "VDB import unit scale", "1", "number", { min: "0.001", max: "100", step: "0.01" }),
        wbPicker("wb-vdb-import-axis", "VDB import up axis", [["y", "Y up"], ["z", "Z up"]], "y"),
        wbInput("wb-seed-domain", "Seed domain", "0", "number", { min: "0", step: "1" }),
        button("Import VDB", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn"),
        button("Import OBJ", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn")
      )),
    row("centimetres, Z up",
      wbRange(
        wbInput("wb-vdb-import-scale-cm", "VDB import unit scale (centimetres)", "0.01", "number", { min: "0.001", max: "100", step: "0.01" }),
        wbPicker("wb-vdb-import-axis-z", "VDB import up axis (Z up)", [["y", "Y up"], ["z", "Z up"]], "z"),
        wbInput("wb-seed-domain-2", "Seed domain (second domain)", "1", "number", { min: "0", step: "1" }),
        button("Import VDB", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn")
      )),
    row("error (positive scale)",
      wbRange(
        wbInput("wb-vdb-import-scale-e", "VDB import unit scale (error)", "0", "number", { min: "0.001", max: "100", step: "0.01", "aria-invalid": "true" }),
        wbInput("wb-seed-domain-e", "Seed domain (error)", "9", "number", { min: "0", step: "1", "aria-invalid": "true" })
      )),
    row("disabled",
      wbRange(
        wbInput("wb-vdb-import-scale-d", "VDB import unit scale (disabled)", "1", "number", { disabled: "" }),
        wbPicker("wb-vdb-import-axis-d", "VDB import up axis (disabled)", [["y", "Y up"], ["z", "Z up"]], "y", { disabled: "" }),
        wbInput("wb-seed-domain-d", "Seed domain (disabled)", "0", "number", { disabled: "" }),
        button("Import VDB", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn", { disabled: "" }),
        button("Import OBJ", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn", { disabled: "" })
      ))
  ));

  const wbCheck = (id, label, checked = false, disabled = false) => {
    const l = el("label", "oe-tl-field spectrum-Checkbox");
    const c = el("input"); c.type = "checkbox"; c.id = id; c.className = "spectrum-Checkbox-input"; c.checked = checked; c.disabled = disabled;
    l.appendChild(c); l.appendChild(el("span", "spectrum-Checkbox-box")); l.appendChild(el("span", "spectrum-Checkbox-label", label)); return l;
  };
  specs.push(card("VDB grid and compression controls",
    row("extra grids, Blosc",
      wbRange(
        wbCheck("wb-vdb-fuel", "Fuel", true),
        wbCheck("wb-vdb-velocity", "Velocity", true),
        wbPicker("wb-vdb-compression", "VDB compression", [["none", "No compression"], ["zip", "Zip"], ["blosc", "Blosc"]], "blosc"),
        button("Download VDB", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn")
      )),
    row("dialog defaults, disabled",
      wbRange(
        wbCheck("wb-vdb-fuel-d", "Fuel", false, true),
        wbCheck("wb-vdb-velocity-d", "Velocity", false, true),
        wbPicker("wb-vdb-compression-d", "VDB compression (disabled)", [["none", "No compression"], ["zip", "Zip"], ["blosc", "Blosc"]], "none", { disabled: "" })
      )),
    row("folder manifest actions",
      wbRange(
        button("Choose GIF folder", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn"),
        button("Choose layer EXR folder", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn")
      ))
  ));

  specs.push(card("MP4 export refusal",
    row("default",
      wbRange(
        el("p", "oe-export-foot", "Not available in this browser: the page has no MP4 encoder. Use Desktop -> Render queue with ffmpeg installed, or in Frame sequence (PNG or EXR) choose PNG, download the sequence ZIP, and run ffmpeg -framerate <fps from manifest.json> -start_number <first frame> -i <name>_%04d.png -c:v libx264 -pix_fmt yuv420p out.mp4."),
        button("Export MP4 (needs desktop ffmpeg)", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn", { disabled: "" })
      )),
    row("error state",
      wbRange(
        el("div", "oe-flash spectrum-InLineAlert", "MP4 frame-range export is not available in the browser: the page has no ffmpeg or MP4 encoder. Use Desktop -> Render queue with ffmpeg, or in Frame sequence (PNG or EXR) choose PNG, download the sequence ZIP and run ffmpeg.")
      ))
  ));

  const nodeValueLine = (id, text) => {
    const p = el("p", "oe-section-note spectrum-HelpText oe-node-value");
    p.id = id;
    p.textContent = text;
    return p;
  };
  // 0.69.0 camera and MIDI import file loading: the file input, loaded value
  // line and negative alert used by the node panel.
  const wbImportFile = el("input", "spectrum-Text-input oe-text");
  wbImportFile.type = "file"; wbImportFile.id = "wb-import-file"; wbImportFile.setAttribute("aria-label", "Choose camera JSON or MIDI file");
  const wbImportFileOff = el("input", "spectrum-Text-input oe-text");
  wbImportFileOff.type = "file"; wbImportFileOff.id = "wb-import-file-off"; wbImportFileOff.disabled = true; wbImportFileOff.setAttribute("aria-label", "Choose camera JSON or MIDI file (disabled)");
  const wbImportErr = el("div", "spectrum-InLineAlert spectrum-InLineAlert--negative oe-info-box");
  wbImportErr.setAttribute("role", "alert");
  wbImportErr.appendChild(el("p", "oe-section-note spectrum-HelpText", "camera shot.json needs a field of view between 1 and 170 degrees, found 400"));
  specs.push(card("Camera and MIDI import file loading",
    row("default", field("Camera JSON or MIDI / note JSON file", wbImportFile)),
    row("disabled", field("Choose file (disabled)", wbImportFileOff)),
    row("loaded value", nodeValueLine("wb-import-value", "Loaded shot.json: position (1.50, 2.50, 3.50) · target (0.00, 0.50, 0.00) · 35.0° · 120.0 bpm · 4 note(s) · 1 track(s) · Drums")),
    row("error", wbImportErr)
  ));

  // 0.69.0 volume node kinds: evaluated plan readouts in on, off and long states.
  specs.push(card("Volume node evaluated plans",
    row("default on", nodeValueLine("wb-volume-value", 'Evaluated value at frame 12 (60 fps): {"on":true,"kind":"blur","radius":2,"passes":2}')),
    row("off", nodeValueLine("wb-volume-value-off", 'Evaluated value at frame 12 (60 fps): {"on":false,"kind":"blur","radius":0,"passes":0}')),
    row("long plan", nodeValueLine("wb-volume-value-long", 'Evaluated value at frame 12 (60 fps): {"on":true,"kind":"volume_remap","source":"smoke","source_range":[0,2],"target_range":[0.1,1.5],"interpolation":"smooth","remapping_curve":[0,0.2,0.8,1],"operator":"add_sub","masking_source":"height","masking_range":[0.1,0.9]}'))
  ));

  specs.push(card("Colour graph evaluated value",
    row("gradient map", nodeValueLine("wb-colour-value", 'Evaluated colour graph value: {"kind":"gradient_map","strength":0.5,"invert":true}')),
    row("long ramp output", nodeValueLine("wb-colour-value-long", 'Evaluated colour graph value: {"kind":"colour_ramp","source":2,"packed":[[0,0.02,0.02,0.03],[333.3333,0.34,0.33,0.32],[666.6667,0.66,0.64,0.61],[1000,0.98,0.95,0.9]],"ordered":[{"at":0,"color":[0.02,0.02,0.03]},{"at":1,"color":[0.98,0.95,0.9]}]}')),
    row("empty", nodeValueLine("wb-colour-value-empty", "Evaluated colour graph value: null"))
  ));

  // 0.70.0 web parity controls: particle spawn range, imported mesh overlay,
  // Pressure/Six Point AOV buttons and the volume processing note.
  const wbMeshFile = el("input", "spectrum-Text-input oe-text");
  wbMeshFile.type = "file"; wbMeshFile.id = "wb-mesh-file"; wbMeshFile.setAttribute("aria-label", "Choose OBJ mesh file");
  const wbMeshFileOff = el("input", "spectrum-Text-input oe-text");
  wbMeshFileOff.type = "file"; wbMeshFileOff.id = "wb-mesh-file-off"; wbMeshFileOff.disabled = true; wbMeshFileOff.setAttribute("aria-label", "Choose OBJ mesh file (disabled)");
  specs.push(card("Imported mesh viewport (0.70.0)",
    row("default", field("OBJ mesh file", wbMeshFile)),
    row("loaded", nodeValueLine("wb-mesh-value", "Loaded chalice.obj: 3 vertices, 2 triangles · placement offset (0.00, 0.00, 0.00) · shaded, opacity 1.00")),
    row("hidden", nodeValueLine("wb-mesh-hidden", "Show in viewport off: mesh bytes kept for this session, 0 lines and 0 triangles drawn")),
    row("disabled", field("Choose OBJ mesh file (disabled)", wbMeshFileOff))
  ));
  specs.push(card("Particle spawn range controls (0.70.0)",
    row("default", wbRange(
      wbPicker("wb-pf-spawn-stream", "Particle stream", [["full", "Full stream"], ["points", "Points only"]], "full"),
      wbInput("wb-pf-spawn-start", "Particle first spawn frame", "0", "number", { min: "0", step: "1" }),
      wbInput("wb-pf-spawn-end", "Particle last spawn frame", "3", "number", { min: "0", step: "1" }),
      wbInput("wb-pf-spawn-filename", "Particle base name", "spark", "text")
    )),
    row("combined file", wbRange(
      wbPicker("wb-pf-spawn-one", "Particle one file per frame (combined)", [["1", "One file per frame"], ["0", "One combined file"]], "0"),
      wbInput("wb-pf-spawn-filename-b", "Particle base name (combined)", "spark", "text")
    )),
    row("error spawn range", wbRange(
      wbInput("wb-pf-spawn-start-e", "Particle first spawn frame (error)", "9", "number", { "aria-invalid": "true" }),
      wbInput("wb-pf-spawn-end-e", "Particle last spawn frame (error)", "2", "number", { "aria-invalid": "true" })
    )),
    row("disabled", wbRange(
      wbInput("wb-pf-spawn-start-d", "Particle first spawn frame (disabled)", "0", "number", { disabled: "" }),
      wbInput("wb-pf-spawn-end-d", "Particle last spawn frame (disabled)", "3", "number", { disabled: "" })
    ))
  ));
  specs.push(card("Pressure and Six Point AOV controls (0.70.0)",
    row("default buttons", wbRange(
      button("Beauty", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn"),
      button("Pressure", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn"),
      button("Six Point", "spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn")
    )),
    row("selected WebGL 2", wbRange(
      button("Pressure", "spectrum-Button spectrum-Button--fill spectrum-Button--accent spectrum-Button--sizeS oe-btn--accent"),
      button("Six Point", "spectrum-Button spectrum-Button--fill spectrum-Button--accent spectrum-Button--sizeS oe-btn--accent")
    )),
    row("WebGL 1 note", el("p", "oe-section-note spectrum-HelpText", "WebGL 1 draws the four base views plus Pressure and Six Point from 8-bit field atlases; the other extra AOVs fall back to Render."))
  ));
  const wbInfoNote = el("p", "oe-info", "The browser evaluates this node with the same maths and parameter names as the desktop for all seven kinds: Constant, Oscillator, Cycle, Math, Time shift, Combine and ADSR. Math, Combine and Time shift read sorted wired Modulator inputs (fallback value when an input is missing); Constant, Oscillator, Cycle and ADSR use their saved value/shape/rate/phase/period/frequency/attack/decay/sustain/release rows, then the range clamp. When a Source remap target is chosen, the browser reads that numeric parameter and applies the desktop input range, response curve, output range and clamp; a missing source node reads 0 before the remap. The Rust live solver applies the generic Output target to its runtime graph copy each step, and integer fields reject the float write as on the desktop.");
  wbInfoNote.id = "wb-modulator-note";
  specs.push(card("Mesh rotation controls (0.72.0)",
    row("default", wbRange(
      wbInput("wb-mesh-rot-x", "Mesh rotation X degrees", "0", "number", { min: "-180", max: "180", step: "1" }),
      wbInput("wb-mesh-rot-y", "Mesh rotation Y degrees", "0", "number", { min: "-180", max: "180", step: "1" }),
      wbInput("wb-mesh-rot-z", "Mesh rotation Z degrees", "0", "number", { min: "-180", max: "180", step: "1" })
    )),
    row("rotated", wbRange(
      wbInput("wb-mesh-rot-x2", "Mesh rotation X degrees (rotated)", "15", "number", { min: "-180", max: "180", step: "1" }),
      wbInput("wb-mesh-rot-y2", "Mesh rotation Y degrees (rotated)", "90", "number", { min: "-180", max: "180", step: "1" }),
      wbInput("wb-mesh-rot-z2", "Mesh rotation Z degrees (rotated)", "45", "number", { min: "-180", max: "180", step: "1" })
    )),
    row("disabled", wbRange(
      wbInput("wb-mesh-rot-x3", "Mesh rotation X degrees (disabled)", "0", "number", { min: "-180", max: "180", step: "1", disabled: "" }),
      wbInput("wb-mesh-rot-z3", "Mesh rotation Z degrees (disabled)", "0", "number", { min: "-180", max: "180", step: "1", disabled: "" })
    ))
  ));
  specs.push(card("Volume limit notice and WebGL 1 AOV fallback note (0.73.0)",
    row("72³ notice", el("p", "oe-scene-note", "Volume Processing skipped: 72³ is above the web limit of 64³, so the viewport shows the unprocessed solver fields. In the software-GL check the worker pass took 6,022 ms and one rendered frame 14,480 ms at 128³, so the limit stays; see docs/measurements/v0.74.0-item2b.md. Use 64³ or lower to apply the 2-node chain.")),
    row("within limit", el("p", "oe-scene-note", "")),
    row("WebGL 1 pressure and six point", el("p", "oe-section-note spectrum-HelpText", "WebGL 1 pass, desktop names and values from 8-bit field atlases")),
    row("WebGL 1 fallback note", el("p", "oe-section-note spectrum-HelpText", "WebGL 1 fallback: shows Render for Emission (WebGL 1 draws Beauty, Density, Temperature, Velocity, Pressure and Six Point natively; the seven fallback AOVs are Emission, Motion Vector, Depth, Normal, Shadow, Scattering, Fuel; they need WebGL 2)"))
  ));
  specs.push(card("Generic modulator evaluation note (0.71.0)",
    wbInfoNote
  ));
  specs.push(card("Smoke age channel note (0.72.0)",
    row("applied", nodeValueLine("wb-age-channel-value", "Smoke age is evaluated in the Rust CPU solver like density and temperature: it advects with the flow, grows by the substep time where there is smoke, resets at the emitter, and travels through the volume chain (Blur, Transform/Slice, target all Remap, Blend age, Volume Blur). The flame colour ramp Smoke age field reads the live age divided by 4."))
  ));
  specs.push(card("Volume processing viewport note (0.70.0)",
    row("applied", nodeValueLine("wb-volume-chain-value", "Volume processing applied to viewport fields up to 64³: Blur, Remap, Transform -> Slice, Volume Remap, Volume Blend (second operand is the processed volume at the Blend step; Mix/Max return the first operand unchanged with one solver volume), Volume Blur; solver fields unchanged.")),
    row("two solvers", nodeValueLine("wb-volume-chain-second", "With two Simulation nodes the browser runs a second live solver and Blend uses its output as the second operand (desktop second-solver behavior); with one solver the processed volume at the Blend step stays the operand.")),
    row("plan only", nodeValueLine("wb-volume-chain-large", "Volume processing plan only above 64³: grid 96³ exceeds the 64³ viewport chain limit; solver fields unchanged.")),
    row("disabled", el("p", "oe-section-note spectrum-HelpText", "Volume chain off: no processing node is wired into Render; the viewport draws the solver fields directly."))
  ));

  specs.push(card("Density self-shadow controls",
    ssSwitch("wb-self-shadow-on", "Density self-shadow", true, false),
    ssSwitch("wb-self-shadow-off", "Density self-shadow (off)", false, false),
    ssSwitch("wb-self-shadow-dis", "Density self-shadow (disabled)", true, true),
    ssSwitch("wb-self-shadow-half", "Half-res density shadow", true, false),
    ssSwitch("wb-self-shadow-half-off", "Half-res density shadow (off)", false, false),
    ssSlider("wb-self-shadow-steps", "Self-shadow steps (0-16, 4 extra taps)", 4, 0, 16, 1),
    row("error (range 0-16)", ssErrField),
    row("volume-light shadow taps", el("p", "oe-section-note spectrum-HelpText", "The same Self-shadow steps value sets the volume-light shadow taps: 0 turns volume-light shadow off, 4 is the default and 8 gives a longer march (max(taps, 2) steps)."))
  ));

  // 0.61.0 motion blur controls: the same Spectrum 2 slider markup and
  // shared styles that the Render panel uses.
  const mbSlider = (id, label, value, disabled) => {
    const rowEl = el("div", "oe-row spectrum-Slider spectrum-Slider--sizeM");
    const head = el("div", "oe-row-head");
    const lab = el("label", "spectrum-FieldLabel", label);
    lab.setAttribute("for", id);
    head.appendChild(lab); rowEl.appendChild(head);
    const inputs = el("div", "oe-row-inputs");
    const r = el("input", "oe-range spectrum-Slider-input");
    r.type = "range"; r.id = id; r.min = "0"; r.max = "2"; r.step = "0.01"; r.value = String(value);
    r.setAttribute("aria-label", label);
    if (disabled) r.disabled = true;
    inputs.appendChild(r);
    const nf = el("span", "spectrum-NumberField spectrum-NumberField--sizeS");
    const n = el("input", "spectrum-NumberField-input oe-num");
    n.type = "number"; n.min = "0"; n.max = "2"; n.step = "0.01"; n.value = String(value);
    n.setAttribute("aria-label", label + " value"); n.setAttribute("inputmode", "decimal");
    if (disabled) n.disabled = true;
    nf.appendChild(n); inputs.appendChild(nf);
    rowEl.appendChild(inputs);
    return rowEl;
  };
  const mbErr = el("input", "spectrum-NumberField-input oe-input--error");
  mbErr.type = "number"; mbErr.min = "0"; mbErr.max = "2"; mbErr.step = "0.01"; mbErr.value = "2.5"; mbErr.setAttribute("aria-invalid", "true"); mbErr.setAttribute("aria-label", "Motion blur shutter (error)");
  const mbErrField = el("span", "spectrum-NumberField spectrum-NumberField--sizeS");
  mbErrField.appendChild(mbErr);
  specs.push(card("Motion blur controls",
    mbSlider("wb-motion-shutter", "Motion blur shutter (frames, 0 is off)", 0.5, false),
    mbSlider("wb-motion-shutter-off", "Motion blur shutter 0 (off, old image)", 0, false),
    mbSlider("wb-motion-shutter-dis", "Motion blur shutter (disabled)", 0.5, true),
    row("error (range 0-2)", mbErrField)
  ));

  specs.push(card("Toast, status bar, toolbar",
    el("div", "oe-toast oe-toast--positive", "Export finished: 120 frames"),
    el("div", "oe-toast oe-toast--negative", "Export failed: no ffmpeg"),
    (() => { const t = el("div", "oe-toolbar"); for (const b of [button("Play", "oe-btn--accent"), button("Reset", "oe-btn--quiet"), button("Fit keys", "oe-btn--quiet")]) t.appendChild(b); return t; })(),
    (() => { const s = el("div", "oe-status"); for (const t of ["frame 6 / 119", "0.10 s", "60 fps", "256³"]) s.appendChild(el("span", null, t)); return s; })(),
    row("loading", (() => { const l = el("div", "oe-skeleton"); l.style.width = "var(--oe-t3-node-card-width)"; return l; })())
  ));

  const dlg = el("div", "oe-dialog");
  dlg.appendChild(el("h3", null, "Export AOVs"));
  dlg.appendChild(el("p", null, "Write temperature, density and fuel passes beside the beauty frames."));
  const foot = el("footer");
  foot.appendChild(button("Cancel"));
  foot.appendChild(button("Export", "oe-btn--accent"));
  dlg.appendChild(foot);
  specs.push(card("Dialog and split pane", dlg, (() => {
    const s = el("div", "oe-split");
    s.appendChild(el("div", null, "Node graph"));
    const h = el("div", "oe-split-handle"); h.setAttribute("role", "separator"); h.setAttribute("aria-orientation", "vertical");
    s.appendChild(h);
    s.appendChild(el("div", null, "Viewport"));
    return s;
  })()));

  const node = el("div", "oe-node oe-node--selected");
  const nh = el("header");
  nh.appendChild(el("span", "oe-node-title", "Simulation — a very long node title that is cut"));
  nh.appendChild(el("span", "oe-node-chip", "emitter"));
  node.appendChild(nh);
  const np = el("div", "oe-node-ports");
  for (const [t, c] of [["emitter", ""], ["volume", "out"]]) np.appendChild(el("div", c, t));
  for (const [t, c] of [["mass flow rate that is cut with an ellipsis", ""], ["", "out"]]) np.appendChild(el("div", c, t));
  node.appendChild(np);
  node.appendChild(el("div", "oe-node-summary", "Summary wraps to at most two lines in a reserved body box, then stops with an ellipsis instead of overprinting the port rows."));
  specs.push(card("Node card", node, row("zoomed out", "ports and summary are hidden below the zoom threshold (desktop primitive)")));

  for (const s of specs) root.appendChild(s);

  // Mode and density switches: tokens only, same names as the desktop modes.
  function segments(host, values, current, onPick) {
    host.textContent = "";
    for (const v of values) {
      const b = el("button", "oe-tab", v.label);
      b.type = "button";
      b.setAttribute("role", "tab");
      b.setAttribute("aria-selected", v.value === current() ? "true" : "false");
      b.addEventListener("click", () => { onPick(v.value); segments(host, values, current, onPick); });
      host.appendChild(b);
    }
  }
  const html = document.documentElement;
  segments(document.getElementById("wb-mode"), [{ label: "Dark", value: "dark" }, { label: "Light", value: "light" }], () => html.getAttribute("data-color-mode"), (v) => { html.setAttribute("data-color-mode", v); try { localStorage.setItem("openember-wb-mode", v); } catch (e) {} });
  segments(document.getElementById("wb-density"), [{ label: "Comfortable", value: "comfortable" }, { label: "Compact", value: "compact" }], () => html.getAttribute("data-density"), (v) => { html.setAttribute("data-density", v); try { localStorage.setItem("openember-wb-density", v); } catch (e) {} });
  try {
    const m = localStorage.getItem("openember-wb-mode"); if (m === "dark" || m === "light") html.setAttribute("data-color-mode", m);
    const d = localStorage.getItem("openember-wb-density"); if (d === "comfortable" || d === "compact") html.setAttribute("data-density", d);
  } catch (e) {}
})();
