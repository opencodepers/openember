// Page-side client for the solver Web Worker (solver-worker.js).
// One request in flight per call; replies are matched by id and resolved as
// promises. The worker runs commands in order, so callers can post freely.

export function createSolverClient() {
  const worker = new Worker(new URL("./solver-worker.js", import.meta.url), { type: "module" });
  let nextId = 1;
  const pending = new Map();
  let failed = null;

  worker.onmessage = (ev) => {
    const m = ev.data || {};
    const p = pending.get(m.id);
    if (!p) return;
    pending.delete(m.id);
    if (m.ok) p.resolve(m);
    else p.reject(new Error(m.error || "the solver worker rejected the call"));
  };
  worker.onerror = (ev) => {
    failed = (ev && ev.message) || "the solver worker failed";
    for (const p of pending.values()) p.reject(new Error(failed));
    pending.clear();
  };

  function call(cmd, args = {}, transfer = []) {
    if (failed) return Promise.reject(new Error(failed));
    return new Promise((resolve, reject) => {
      const id = nextId++;
      pending.set(id, { resolve, reject });
      worker.postMessage({ id, cmd, args }, transfer);
    });
  }

  return { call, worker };
}
