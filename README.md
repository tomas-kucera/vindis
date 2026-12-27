# Vindis

Signed licence keys that an app checks offline: no activation, no server. Keys that leak are revoked
by a signed list the app can fetch.

| Here | Holds |
| --- | --- |
| `GUIDE.md` | How to add licensing to an app, with Rust, Go and TypeScript examples |
| `FORMAT.md` | What a key and a refused list are; every reading library follows it |
| `testdata/vectors.json` | Keys and lists every reading library must accept or refuse |
| `rust/` | Rust library (crate `vindis`) |
| `go/` | Go library, standard library only |
| `ts/` | TypeScript library for Electron and Node, no dependencies; `package.json` is at the top |

Keys are made with a separate tool, `vindis-issuer`.

## Licence

MIT (`LICENSE-MIT`) or Apache 2.0 (`LICENSE-APACHE`), whichever you prefer. A contribution is taken
under both.
