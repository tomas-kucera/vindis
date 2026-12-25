//! Writes `testdata/vectors.json`: `cargo run --features sign --example vectors`.

#[path = "../tests/common/mod.rs"]
mod common;

fn main() {
    std::fs::write(common::file(), common::vectors()).expect("the file is written");
}
