# TestBlood

TestBlood is an experimental implementation of the **Raktic** programming language. It currently provides a Rust interpreter and command-line interface, with the original Python interpreter retained as a reference implementation.

## Requirements

- Rust 1.85 or newer (edition 2024)
- Python 3 to run the reference interpreter and Rust/Python parity test

## Quick start

Run the example program:

```powershell
cargo run -p blood-cli -- example.rakt
```

Start an interactive Raktic session:

```powershell
cargo run -p blood-cli
```

Build the standalone `raktic` executable:

```powershell
cargo build -p blood-cli --release
```

The Python reference can run the example with `python blood.py example.rakt` or start an interactive session with `python blood.py`.

## Language preview

```rakt
# Comments start with #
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

The current interpreter supports:

- Integer, string, and boolean (`true`/`false`) values
- Variable declarations with `let` and assignment
- `print`, `if`/`else`, and `while`
- Arithmetic: `+`, `-`, `*`, `/`, `%`
- Comparisons: `==`, `!=`, `<`, `>`, `<=`, `>=`

Integers have arbitrary precision, and integer division rounds down. Strings can be concatenated with `+`. Unary operators and string escape sequences are not currently supported.

## Tests

```powershell
cargo test --workspace
python -m unittest -v
```

The Rust integration test checks representative output and errors against the Python reference. Python must be available as `python` on `PATH`; alternatively, set `PYTHON` to the Python executable.

## Project status

The Rust interpreter implements the language preview above. Typed effects, injectable capabilities, model checking, native and WebAssembly compilation, UI targets, editor integrations, and a self-hosting compiler are future work. Performance and binary-size comparisons have not been independently verified by this project.
