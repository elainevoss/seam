/**
 * seam — TypeScript API over the Rust core.
 *
 * The .wasm is built by wasm-pack; this package
 * re-exports the typed bindings and adds the
 * convenience wrappers.
 */
import init, { hash as rustHash, buffer as rustBuffer }
  from "./seam_core";

let ready: Promise<void> | null = null;

/** Load the wasm module once. */
export function initSeam(): Promise<void> {
  if (!ready) ready = init();
  return ready;
}

/** FNV-1a hash of a Uint8Array -> hex string. */
export async function hash(bytes: Uint8Array): Promise<string> {
  await initSeam();
  return rustHash(bytes);
}

/** Buffer round-trip (used in the perf suite). */
export async function buffer(bytes: Uint8Array): Promise<Uint8Array> {
  await initSeam();
  return rustBuffer(bytes);
}
