// Second Simulation solver helpers (v0.72.0 item 3).
//
// Desktop `second_solver.rs` gives the second Simulation node in node order a
// solver of its own, with only the emitters, forces, masks and colliders wired
// into that node. The browser wasm engine compiles the first Simulation node
// in node order; this module builds a copy of the project with the second
// Simulation moved to the front, so a second wasm engine instance solves the
// same second node with its own wiring.

export function simulationNodes(graph) {
  const nodes = Array.isArray(graph?.nodes) ? graph.nodes : [];
  return nodes.filter((node) => node && node.type === "simulation");
}

// The second Simulation node in node order, or null when there is only one.
export function secondSimulationNode(graph) {
  return simulationNodes(graph)[1] || null;
}

export function hasSecondSolver(graph) {
  return Boolean(secondSimulationNode(graph));
}

// JSON string for the second solver's engine, or null when the project has
// fewer than two Simulation nodes. The input project is not changed.
export function secondSimulationProject(project) {
  if (!project || typeof project !== "object" || !project.document?.graph) return null;
  const copy = typeof structuredClone === "function"
    ? structuredClone(project)
    : JSON.parse(JSON.stringify(project));
  const graph = copy.document.graph;
  const sims = simulationNodes(graph);
  if (sims.length < 2) return null;
  const firstIndex = graph.nodes.indexOf(sims[0]);
  const secondIndex = graph.nodes.indexOf(sims[1]);
  const [second] = graph.nodes.splice(secondIndex, 1);
  graph.nodes.splice(firstIndex, 0, second);
  return JSON.stringify(copy);
}
