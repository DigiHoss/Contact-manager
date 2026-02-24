# struct-control-manager


A simple contact manager CLI demonstrating use of structs, file persistence, and basic CRUD in Rust.

## Features

- Add, view, search, and delete contacts via a menu-driven CLI.
- Each contact has a unique `id`, `name`, `phone`, and `email`.
- Contacts are persisted in a plain text file (`contacts.txt`) for data retention between runs.
- Search contacts by name or email.
- Delete contacts by their unique id.
- All operations use basic file I/O (no external crates required).

Build

```powershell
cargo build --release
```

Run

```powershell
cargo run --release
```


## Notes / Next steps

- Consider switching to JSON storage (e.g., using `serde`) for more robust data handling.
- Add unit tests for the CRUD operations.
- Improve the UI and use `clap` for a more flexible CLI.

---

## License

MIT — see LICENSE file.
