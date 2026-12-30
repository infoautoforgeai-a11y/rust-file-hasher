# rust-file-hasher

Stream files through SHA-256 and print checksum lines compatible with common checksum tools.

```sh
cargo run -- Cargo.toml README.md
cargo test
```

Files are read in fixed-size chunks, so large inputs do not need to fit in memory. The program does not modify files.

## License

MIT.
