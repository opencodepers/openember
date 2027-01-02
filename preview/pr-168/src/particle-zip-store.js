// IndexedDB storage for the last downloaded particle range ZIP.
//
// v0.63.0 kept the last ZIP only in page memory (`state.lastParticleZip`), so
// a reload lost the manifest and every frame was encoded again. This module
// stores one record under a fixed key in a small IndexedDB database. The record
// holds the ZIP bytes and the parsed manifest; callers still pass the bytes
// through `buildParticleRangeZip` / `particleZipResumePlan`, which check the
// manifest settings, byte sizes and FNV-1a checksums before reusing a frame.
//
// All functions reject with a clear Error when IndexedDB is unavailable or the
// transaction fails. The UI catches those errors and reports that saved-ZIP
// resume after reload is off; a normal ZIP download still works.

const DB_NAME = "openember-web";
const DB_VERSION = 1;
const STORE_NAME = "particle-zips";
const RECORD_KEY = "last";

function storageUnavailable() {
  return typeof indexedDB === "undefined" || indexedDB === null;
}

function openDatabase() {
  return new Promise((resolve, reject) => {
    if (storageUnavailable()) {
      reject(new Error("IndexedDB is not available in this browser"));
      return;
    }
    let request;
    try {
      request = indexedDB.open(DB_NAME, DB_VERSION);
    } catch (err) {
      reject(new Error("IndexedDB could not open: " + (err && err.message ? err.message : String(err))));
      return;
    }
    request.onupgradeneeded = () => {
      const db = request.result;
      if (!db.objectStoreNames.contains(STORE_NAME)) db.createObjectStore(STORE_NAME);
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error || new Error("IndexedDB could not open"));
    request.onblocked = () => reject(new Error("IndexedDB is blocked by another tab"));
  });
}

function transactionDone(tx) {
  return new Promise((resolve, reject) => {
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error || new Error("IndexedDB transaction failed"));
    tx.onabort = () => reject(tx.error || new Error("IndexedDB transaction aborted"));
  });
}

/** Saves the record under the fixed `last` key. Record is plain JSON plus ZIP bytes. */
export async function saveParticleZip(record) {
  if (!record || !record.bytes) throw new Error("saveParticleZip needs ZIP bytes");
  const db = await openDatabase();
  try {
    const tx = db.transaction(STORE_NAME, "readwrite");
    const done = transactionDone(tx);
    tx.objectStore(STORE_NAME).put(record, RECORD_KEY);
    await done;
  } finally {
    db.close();
  }
}

/** Reads the last saved record, or null when none was stored. */
export async function loadParticleZip() {
  const db = await openDatabase();
  try {
    const tx = db.transaction(STORE_NAME, "readonly");
    const done = transactionDone(tx);
    const request = tx.objectStore(STORE_NAME).get(RECORD_KEY);
    const value = await new Promise((resolve, reject) => {
      request.onsuccess = () => resolve(request.result || null);
      request.onerror = () => reject(request.error || new Error("IndexedDB could not read the saved particle ZIP"));
    });
    await done;
    return value || null;
  } finally {
    db.close();
  }
}

/** Removes the saved record so the next export writes fresh frames. */
export async function clearParticleZip() {
  const db = await openDatabase();
  try {
    const tx = db.transaction(STORE_NAME, "readwrite");
    const done = transactionDone(tx);
    tx.objectStore(STORE_NAME).delete(RECORD_KEY);
    await done;
  } finally {
    db.close();
  }
}
