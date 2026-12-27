#![allow(dead_code)]

#[derive(Debug, onlyerror::Error)]
enum MyError {
    /// Something went wrong
    Failed
}

fn main() {}
