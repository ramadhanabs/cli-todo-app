### 1. CLI Todo App

Build a simple todo list manager that saves to a JSON file.

**Concepts covered:**

- Variables, structs, enums
- `Vec<T>`, `String`
- File I/O (`std::fs`)
- JSON with `serde`
- Error handling with `Result` and `?`
- `match` expressions

**Features:**

```bash
todo add "Buy groceries"
todo list
todo complete 1
todo remove 1
```

**Crates:** `serde`, `serde_json`, `clap` (for CLI args)

Standard Library Modules

  use std::env;           // For reading CLI arguments
  use std::fs;            // For file operations (read/write)

  ★ Insight ─────────────────────────────────────
  • std::env::args() - Returns iterator of command-line arguments
  • std::fs::read_to_string() - Reads entire file into a String
  • std::fs::write() - Writes String/bytes to a file
  ─────────────────────────────────────────────────

  External Crates (add to Cargo.toml)

  [dependencies]
  serde = { version = "1.0", features = ["derive"] }
  serde_json = "1.0"

  What they do:

- serde - Serialization/deserialization framework (converting Rust structs ↔
  data formats)
- serde_json - JSON-specific implementation for serde

  ★ Insight ─────────────────────────────────────
  • Use #[derive(Serialize, Deserialize)] on your structs
  • serde_json::from_str() - Converts JSON string → Rust struct
  • serde_json::to_string_pretty() - Converts Rust struct → JSON string
  ─────────────────────────────────────────────────

  Key Types/Functions to Look Up

- Vec::collect() - Convert iterator to vector
- Option::get() - Safely access vector elements
- str::join() - Combine string slices
- match expression - Pattern matching for commands
- Result and Option - Rust's error handling types
