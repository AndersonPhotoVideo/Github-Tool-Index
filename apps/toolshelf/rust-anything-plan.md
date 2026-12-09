# Rust migration plan: viewer (TypeScript/JavaScript)

1 package, 3 source files (697 lines), 0 test files, 0 UI files, grouped into 3 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 3 | 0 | 0 | 0 |

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `vector.js` | 119 | 60 | 73 | 0 | wasm-bindgen | String offsets and slicing (5); Intl and locale-aware strings (1); Insertion-ordered maps and object keys (9) |
| 2 | `filter.js` | 57 | 59 | 89 | 0 | wasm-bindgen | Intl and locale-aware strings (1); Insertion-ordered maps and object keys (3) |

### `vector.js`

119 lines in 1 file, wave 0, priority 60, readiness 73, bridge **wasm-bindgen**.

- Leaf: imports no other unit.
- No tests found: write characterization tests against the original code first.
- Portable code: wasm-bindgen keeps it running in browsers and Node. It needs the wasm32-unknown-unknown target and wasm-bindgen; `bridge --kind napi` runs with what Node already has.
- String offsets and slicing x5: `vector.js:53`, `vector.js:54`, `vector.js:55`
- Intl and locale-aware strings x1: `vector.js:145`
- Insertion-ordered maps and object keys x9: `vector.js:11`, `vector.js:61`, `vector.js:71`
- Number semantics x2: `vector.js:90`, `vector.js:107`

### `filter.js`

57 lines in 1 file, wave 0, priority 59, readiness 89, bridge **wasm-bindgen**.

- Leaf: imports no other unit.
- No tests found: write characterization tests against the original code first.
- Portable code: wasm-bindgen keeps it running in browsers and Node. It needs the wasm32-unknown-unknown target and wasm-bindgen; `bridge --kind napi` runs with what Node already has.
- Intl and locale-aware strings x1: `filter.js:48`
- Insertion-ordered maps and object keys x3: `filter.js:17`, `filter.js:45`, `filter.js:59`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. viewer (`.`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `filter.js` | ready | 57 | 89 | wasm-bindgen | Intl and locale-aware strings (1); Insertion-ordered maps and object keys (3) |
| 0 | `vector.js` | ready | 119 | 73 | wasm-bindgen | String offsets and slicing (5); Intl and locale-aware strings (1) |
| 1 | `app.js` | ready | 521 | 58 | wasm-bindgen | String offsets and slicing (2); Async and promises (7) |

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **JSON round-trips** (Low): JSON.stringify key order and number formatting must match `serde_json` output if the result is user-visible.
- **Intl and locale-aware strings** (High): `Intl.Segmenter`, `Intl.Collator`, `normalize` and the `toLocale*` methods run on the engine's ICU data. ICU4X (`icu_segmenter`, `icu_collator`, `icu_normalizer`) covers them, but engines still differ at the edges: V8 splits a katakana compound such as "ドラゴンクエスト" with its CJK dictionary where ICU4X keeps it whole. Record CJK, Thai and accented inputs, and list a difference you accept in `known-diffs.jsonl`.
- **URL and encoding APIs** (Medium): `new URL` and `URLSearchParams` follow the WHATWG URL standard: the `url` crate does too (`host` with a default port dropped, IDNA to Punycode, `query_pairs` for `searchParams`). `atob` validates its input before decoding, `TextDecoder` replaces bad UTF-8 and drops a leading BOM, `btoa` takes Latin-1: port each exactly, and record malformed inputs.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.
