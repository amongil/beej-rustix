# beej-rustix

Going through Beej's Guide to Network Programming while learning Rust. Using [rustix](https://crates.io/crates/rustix) for the low-level networking bits (couldn't find any existing examples, so here we are).

## Running the examples

Each example lives in its own little crate. Just cd in and run it:

```sh
cd chapter5
cargo run -- somehost.example.com

cd chapter6/server
cargo run

cd chapter6/talker
cargo run -- hostname "hello there"
```

Most will print a usage line if you don't pass the right args. Have fun!