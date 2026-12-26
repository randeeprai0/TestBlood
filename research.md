# Planning Research

## Rust core decision

- **Decision**: Build the compiler/runtime in Rust and keep the current Python interpreter as a temporary behavior reference.
- **Rationale**: This aligns with the requested ownership-based memory safety, native compilation, and freestanding WebAssembly direction while avoiding an unreviewable all-at-once rewrite.
- **Alternatives considered**: Continuing in Python would allow incremental syntax/tooling work but would not establish the requested no-GC runtime or native compiler foundation.
- **Implementation detail**: Use `num-bigint` so Rust preserves the reference interpreter's arbitrary-precision integers without a garbage collector; Rust ownership controls allocation lifetimes.

## Decisions deferred

- **UI framework**: Not specified. Select during the UI phase after the core/backend boundary is stable.
- **Type/effect syntax and ownership rules**: Not specified by the request. The plan requires a written language contract before implementation.
- **Performance thresholds**: No numeric target or benchmark methodology supplied. Comparative claims must remain qualified until a reproducible harness and independent review exist.

## Environment observation

The workspace began with a small Python interpreter and unit tests. Rustup was installed for the current user after approval, and the Rust 1.101.0 compiler/Cargo 1.101.0 toolchain is available.
