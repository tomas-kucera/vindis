# Vindis

Signed licence keys that an app checks offline: no activation, no server.

| Here | Holds |
| --- | --- |
| `FORMAT.md` | What a key is; every reading library follows it |
| `testdata/vectors.json` | Keys every reading library must accept or refuse |
| `rust/` | Rust library (crate `vindis`) |

A Go library comes next. Keys are made with a separate tool, `vindis-issuer`.
