# Vindis

Signed licence keys that an app checks offline: no activation, no server. Keys that leak are refused
by a signed list the app can fetch.

| Here | Holds |
| --- | --- |
| `FORMAT.md` | What a key and a refused list are; every reading library follows it |
| `testdata/vectors.json` | Keys and lists every reading library must accept or refuse |
| `rust/` | Rust library (crate `vindis`) |

A Go library comes next. Keys are made with a separate tool, `vindis-issuer`.
