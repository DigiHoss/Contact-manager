# struct-control-manager

A simple contact manager CLI demonstrating use of structs and basic CRUD in Rust.

Summary

- Provides an in-memory contact manager with Add, View, Search, Delete operations.
- Stores contacts in a `Vec<Contact>` and demonstrates simple iteration and filtering.

Build

```powershell
cargo build --release
```

Run

```powershell
cargo run --release
```

Notes / Next steps

- Add persistence (e.g., save contacts to a JSON file using `serde`).
- Add unit tests for the CRUD operations.
- Improve the UI and use `clap` for a more flexible CLI.

License

MIT — see LICENSE file.
