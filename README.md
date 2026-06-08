<p align="center"><img src="logo.svg" width="96" height="96" alt="foundry-baseconv"></p>

<h1 align="center">foundry-baseconv</h1>

<p align="center">From-scratch base <b>2..36</b> conversion of arbitrary-length integers in pure, zero-dependency Rust — also compiles to WebAssembly.</p>

<p align="center">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-blue">
  <img alt="Dependencies" src="https://img.shields.io/badge/dependencies-0-brightgreen">
  <img alt="Rust" src="https://img.shields.io/badge/rust-stable-orange">
  <img alt="WASM" src="https://img.shields.io/badge/wasm-ready-654ff0">
  <img alt="Tests" src="https://img.shields.io/badge/tests-passing-success">
</p>



---

Part of the **Foundry Tools** engines: behind the in-browser Base Converter. Uses digit-array math
(repeated division on a `Vec` of digits), so it converts numbers far larger than `u128`.
`#![forbid(unsafe_code)]`.

## Use it (Rust)
```rust
use foundry_baseconv::{convert, to_common};
assert_eq!(convert("ff", 16, 10).unwrap(), "255");
// arbitrary precision:
let big = "12345678901234567890123456789012345678901";
let b36 = convert(big, 10, 36).unwrap();        // "f9v37e7dypp8ct9prnx26cgdh1"
assert_eq!(convert(&b36, 36, 10).unwrap(), big); // round-trips
let (bin, oct, dec, hex) = to_common("ff", 16).unwrap();
```

## Use it (WebAssembly)
```bash
wasm-pack build --target web --release
```
```js
import init, { convert } from "./pkg/foundry_baseconv.js";
await init();
convert("11111111", 2, 16); // "ff"
```

## Test
```bash
cargo test   # roundtrips, >u128 big-int (vs Node BigInt), cross-base property, invalid-digit/base errors
```

## License
MIT © Ross Ward
