# TestBlood

TestBlood is an experimental implementation of the **Raktic** programming language. The repository currently contains a Rust-hosted interpreter and the original Python interpreter as a behavior reference.

## Run

Run a Raktic program with the Rust CLI:

```powershell
cargo run -p blood-cli -- example.rakt
```

The built executable is named `raktic`.

Start an interactive Rust session:

```powershell
cargo run -p blood-cli
```

The Python reference implementation can still be run with `python blood.py [file]`.

## Syntax

```rakt
# Comment
let count = 5
count = count - 1

print(count)

if (count > 0) {
    print("positive")
} else {
    print("not positive")
}

while (count < 10) {
    count = count + 1
}
```

Supported values are integers, strings, and booleans (`true`, `false`). Operators include
`+`, `-`, `*`, `/`, `%`, `==`, `!=`, `<`, `>`, `<=`, and `>=`.

## Test

```powershell
cargo test --workspace
python -m unittest -v
```

The Rust parity test invokes `python` from `PATH` (or the executable named by `PYTHON`) while the Python reference remains in the repository.

## Project status

The Rust interpreter currently covers the existing language subset: integers, strings, booleans, variables, arithmetic, comparisons, printing, and `if`/`while` blocks. Typed effects, injectable capabilities, model checking, Raktic-to-native/WASM compilation, UI targets, the full CLI/editor toolchain, and a self-hosting compiler are planned, not yet implemented. Comparative speed and binary-size claims are not verified by this project.
