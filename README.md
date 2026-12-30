# TestBlood

TestBlood is an experimental implementation of the **Raktic** programming language. It includes a Rust interpreter and CLI, plus the original Python interpreter as a behavior reference.

## Requirements

- Rust 1.85 or newer (edition 2024)
- Python 3 for the reference interpreter and Rust/Python parity test

## Quick start

Run the example:

```powershell
cargo run -p blood-cli -- example.rakt
```

Start the interactive interpreter:

```powershell
cargo run -p blood-cli
```

To build the `raktic` executable:

```powershell
cargo build -p blood-cli --release
```

The Python reference can also run a program with `python blood.py example.rakt`, or start interactively with `python blood.py`.

## Language preview

```rakt
# Variables, arithmetic, and control flow
let count = 3

while (count > 0) {
    print(count)
    count = count - 1
}

if (count == 0) {
    print("Done")
} else {
    print("Unexpected")
}
```

The current interpreter supports integers, strings, booleans (`true` and `false`), variables, assignment, `print`, `if`/`else`, and `while`. Operators are `+`, `-`, `*`, `/`, `%`, `==`, `!=`, `<`, `>`, `<=`, and `>=`. Integer division rounds down.

## Tests

```powershell
cargo test --workspace
python -m unittest -v
```

The Rust integration test compares representative output and errors against the Python reference. Python must be available as `python` on `PATH`; alternatively, set `PYTHON` to the Python executable.

## Project status

The Rust interpreter currently implements the language preview above. Typed effects, injectable capabilities, model checking, native and WebAssembly compilation, UI targets, the complete CLI/editor toolchain, and a self-hosting compiler are future work. Performance and binary-size claims have not been independently verified by this project.
