seam
======

TypeScript + Rust via WASM (2022). Co-led with
arthurbennett00: he owns the Rust side (crates),
I own the TS package and the DX.

Layout
------
    crates/seam-core   the Rust core (buffers, hash)
    crates/seam-gen    type generation (Rust -> .d.ts)
    packages/seam      the TS package (wasm-bindgen)
Build
-----

    wasm-pack build crates/seam-core
Then `npm i packages/seam` in your app:

    import { hash, buffer } from "seam";
    const h = hash(bytes);
