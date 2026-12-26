# Implementation Plan: Raktic Rust Compiler and Toolchain

**Date**: 2026-12-27 | **Spec**: User request (2026-12-27)

## Summary

Build Raktic incrementally around a Rust compiler/runtime, preserving the current Python interpreter as a temporary behavior oracle. First port the existing language subset and establish parity tests; then add checked effects and injectable capabilities, verification, native/WASM targets, the CLI/editor ecosystem, and a self-hosting compiler. Keep platform and benchmark statements explicitly limited to what the project can reproduce and verify.

## Technical Context

**Language/Version**: Rust (minimum supported version to be selected when the workspace is created); current reference implementation is Python 3.
**Primary Dependencies**: Rust standard library plus `num-bigint`/`num-traits` for preserving Python's arbitrary-precision integer behavior; select target-specific and UI dependencies during the relevant phase.
**Storage**: No persistent storage in the current interpreter. Filesystem and clock access are future injectable capabilities.
**Testing**: Cargo unit/integration tests plus differential output/error checks against `blood.py`.
**Target Platform**: Native macOS/Linux/Windows as supported by Rust; `wasm32-unknown-unknown`; browser UI and native UI are later phases.
**Performance Goals**: No numeric threshold is specified. Do not make comparative speed or binary-size claims until reproducible benchmark suites and review evidence exist.
**Constraints**: Preserve current examples and language behavior during the first port; no garbage collector in the Rust runtime; fail explicitly for unsupported syntax or target capabilities. Windows UI support remains experimental unless separately validated.

## Constitution Check

No project constitution was present in the workspace. The plan therefore follows these task constraints: preserve existing observable behavior first, keep the initial Rust core dependency-light, test target-specific claims, and avoid presenting roadmap items or unverified benchmarks as shipped capabilities.

## Applied Guidelines

No framework-migration guideline applies to this Rust compiler/runtime implementation. Cross-platform and WASM requirements will be validated against actual generated artifacts rather than inferred from successful host builds.

## Implementation Steps

### Step 1: Establish the Rust core and preserve current behavior
- **Requirements**: REQ-001
- **Design inputs**: Existing `blood.py`, `test_blood.py`, `example.rakt`, and `README.md`.
- **Description**: Add a Rust workspace and a minimal executable/library split. Port the currently supported lexer, parser, evaluator, errors, and file/REPL entry points. Keep the Python interpreter during transition and use it for differential regression tests. Do not expand syntax until parity is stable.

### Step 2: Define safe values, typed effects, and injectable environments
- **Requirements**: REQ-002
- **Design inputs**: Rust core from Step 1; exact ownership and effect syntax must be documented before implementation.
- **Description**: Specify compile-time type and ownership rules and `needs`/`fails` effect semantics. Route effectful operations through injected capabilities, beginning with in-memory filesystem and fixed-clock test implementations. Add bounded verification/model-checking support for a documented subset; state unsupported cases clearly.

### Step 3: Add native and freestanding WebAssembly targets
- **Requirements**: REQ-003
- **Design inputs**: Stable core and effect/capability boundaries from Steps 1–2; UI framework decision is deferred.
- **Description**: Add a native backend and a `wasm32-unknown-unknown` backend. Verify the WASM module has no unintended WASI/host imports, and test the documented capability boundary. Separately select and validate native UI technology for macOS/Linux and browser UI; keep Windows support labeled experimental until tested.

### Step 4: Deliver the CLI and editor integrations
- **Requirements**: REQ-004
- **Design inputs**: Stable compiler APIs and output formats from Steps 1–3.
- **Description**: Build the `raktic` CLI with build, check, lint, test, benchmark, profile, and package commands. Add editor integration through documented protocols and independently testable adapters for VS Code, Zed, Neovim, and Sublime Text.

### Step 5: Bootstrap, verify, and substantiate claims
- **Requirements**: REQ-002, REQ-004, REQ-005
- **Design inputs**: Complete Rust compiler, stable language specification, target builds, and CLI from prior steps.
- **Description**: Implement a self-hosting compiler in Raktic and verify bootstrap consistency. Add reproducible model-checking and benchmark suites. Publish only measurements produced by the checked-in harness, with workload, hardware, toolchain, and comparison details; keep third-party claims attributed and unendorsed unless independently reproduced.

## Project Structure

```text
Cargo.toml
crates/
  blood-core/       # lexer, parser, AST, evaluator, diagnostics
  blood-cli/        # blood command and build orchestration
  blood-codegen/    # native and wasm target backends
  blood-verify/     # bounded model checking and verification
tests/
  fixtures/         # shared Raktic programs for Python/Rust parity
editors/
  vscode/
  zed/
  neovim/
  sublime/
ui/                 # native and browser UI (framework TBD)
blood.py            # temporary behavior reference during transition
```

## Testing Strategy

- **appType**: Language implementation, compiler, CLI, and later UI.
- **Critical user journeys**:
  1. Run existing Raktic source files and match current output/errors.
  2. Reject ill-typed or undeclared-effect programs with source diagnostics.
  3. Run effectful code using injected `MemFs` and fixed clock implementations.
  4. Build and execute native artifacts; instantiate freestanding WASM without undeclared host imports.
  5. Run CLI checks/tests and verify compiler bootstrap consistency.
- **primaryValidationStack**: `cargo test`, Rust formatting/lints, parity tests against Python, and target-specific native/WASM smoke tests.
- **fallbackMatrix**:
  - `infra-tier`: In-memory capability implementations; no external service required for core tests.
  - `browser-tier`: Browser automation when browser UI is introduced; otherwise test WASM modules directly.
- **Environment requirements**: Rust toolchain; WASM target and runtime for WASM validation; platform-specific runners for release claims; browser tooling only for UI tests.
- **knownGaps**: UI framework, exact type/effect semantics, and bootstrap format remain to be decided. This Windows environment lacks the MSVC linker; local Rust validation uses the GNU toolchain from an ASCII temporary path because MinGW cannot handle the workspace's Unicode path.
- **Test data strategy**: Reuse `example.rakt` and exercise a shared parity corpus through both the Rust interpreter and Python reference; isolate each test's injected environment.
- **Acceptance criteria**: Each phase passes its focused tests; parity holds before language expansion; a target is not called supported until its build and runtime smoke test pass; performance claims require reproducible evidence.
- **Validation review expectations**: Check language compatibility, diagnostics, host capability imports, target coverage, bootstrap reproducibility, and benchmark provenance.

## Requirement Mapping

| REQ ID | Description | Plan Items | Implementation Evidence |
|--------|-------------|------------|------------------------|
| REQ-001 | Rust core delivers ownership-based memory safety and a no-GC runtime while preserving current language behavior. | 1.1, 1.2 | `crates/blood-core/`, shared parity fixtures, Cargo tests |
| REQ-002 | Typed `needs`/`fails` effects, injectable environments such as `MemFs` and fixed clocks, and built-in bounded model checking/verification. | 2.1, 2.2, 2.3, 5.1 | Effect/type checker, capability interfaces, verification tests and docs |
| REQ-003 | Native and freestanding `wasm32-unknown-unknown` compilation plus native/browser UI targets, with Windows UI explicitly experimental until validated. | 3.1, 3.2 | Backend artifacts, import checks, UI platform builds and smoke tests |
| REQ-004 | Self-hosting compiler, `raktic` CLI commands, and editor integrations for VS Code, Zed, Neovim, and Sublime Text. | 4.1, 4.2, 5.1 | CLI integration tests, editor adapters, bootstrap comparison |
| REQ-005 | Performance and WASM-size claims are reported with reproducible, independently reviewable evidence; unverified claims remain attributed and qualified. | 5.2 | Checked-in benchmark suite, raw results, workload/toolchain metadata |

## Task Breakdown

### Phase 1: Setup
- [x] T001 [Plan:1.1] Create the Cargo workspace and `crates/blood-core` plus `crates/blood-cli` manifests and minimal entry points.
- [x] T002 [Plan:1.1] Define a parity corpus from `example.rakt` and cases in `test_blood.py` for both interpreter runs.

### Phase 2: Foundational parity
- [x] T003 [Plan:1.2] Port lexing, parsing, evaluation, errors, file execution, and REPL behavior into `crates/blood-core` and `crates/blood-cli`.
- [x] T004 [Plan:1.2] Add differential tests that compare Rust output and error behavior against the Python reference.
- [ ] T005 [Plan:2.1] Specify Raktic value, ownership, type, and `needs`/`fails` effect rules before extending the grammar.
- [ ] T006 [Plan:2.2] Implement capability injection with deterministic in-memory filesystem and fixed-clock test doubles.
- [ ] T007 [Plan:2.3,5.1] Define the supported verification subset and add bounded model-checking tests with explicit unsupported-case diagnostics.

### Phase 3: Target and developer workflows
- [ ] T008 [Plan:3.1] Add native and freestanding WASM backends with artifact and host-import validation.
- [ ] T009 [Plan:3.2] Select a UI framework and build macOS/Linux/browser targets; document and gate experimental Windows coverage.
- [ ] T010 [Plan:4.1] Implement `raktic` build/check/lint/test/bench/profile/package subcommands with focused CLI tests.
- [ ] T011 [Plan:4.2] Implement and smoke-test editor integration adapters for VS Code, Zed, Neovim, and Sublime Text.

### Phase 4: Self-hosting and evidence
- [ ] T012 [Plan:5.1] Port the compiler to Raktic and add a repeatable bootstrap consistency test.
- [ ] T013 [Plan:5.2] Add reproducible performance and WASM-size suites; record provenance and publish only results produced by the harness.
