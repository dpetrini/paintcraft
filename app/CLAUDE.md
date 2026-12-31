# CLAUDE.md — Rust Guardrails for C Systems Developers

## Role & Context
The primary human reviewer is an experienced **C systems programmer** who is transitioning to Rust. Optimize all generated code for **clarity, explicit data flow, predictable performance, and safety** rather than clever type-level abstractions.

---

## 1. Core Safety & Escape-Hatch Rules
- **Forbid `unsafe` by default:** Never introduce `unsafe` blocks unless strictly required for FFI (e.g., C/CUDA/SystemC bindings) or hardware memory-mapped I/O.
  - When `unsafe` is unavoidable, isolate it in a dedicated minimal wrapper function, document the exact safety invariants (`// SAFETY: ...`), and expose a safe Rust API around it.
- **No `.unwrap()` or `.expect()` in production paths:** Propagate errors explicitly using `Result<T, E>` and the `?` operator. `.unwrap()` is permitted only inside `#[cfg(test)]` unit tests.
- **No silent panics:** Avoid indexing slices directly (`arr[i]`) when bounds are not statically proven; prefer `.get(i)` with explicit error handling or safe iterators.

---

## 2. Style & Readability (C-Developer Friendly)
- **Favor explicitness over cleverness:** Write straightforward procedural/data-oriented Rust (`struct` + `impl` + plain functions). Avoid heavy trait hierarchies, complex generics, macro magic, or deep functional iterator chains when a simple `for` loop is clearer.
- **Keep lifetimes simple:** Prefer owned data (`String`, `Vec<T>`, `Box<T>`) or simple single-level references (`&T`, `&mut T`) at module boundaries. Avoid complex multi-lifetime annotations (`<'a, 'b>`) unless profiling proves an allocation bottleneck.
- **Explicit types on public interfaces:** All public functions and struct fields must have clear, self-documenting types. Avoid returning `impl Trait` if a concrete type is straightforward.
- **Translate C idioms cleanly:**
  - Use `enum` with data instead of tagged unions (`union` + `type` tag).
  - Use `Result<T, Error>` instead of integer return codes + out-pointers.
  - Use `Option<T>` instead of `NULL` pointers.
  - Use `RAII` (`Drop`) for deterministic cleanup of file descriptors, sockets, or C pointers instead of `goto cleanup`.

---

## 3. Error Handling & Dependencies
- **Application crates:** Use `anyhow::Result<T>` with `.context("...")` for clear error traces.
- **Library crates:** Define clean, explicit error enums using `thiserror`.
- **Minimal dependencies:** Keep `Cargo.toml` lean. Prefer the Rust standard library (`std`) before pulling in third-party crates. Do not add async runtimes (`tokio`) unless true non-blocking network/I/O concurrency is required; prefer standard OS threads (`std::thread`) or data parallelism (`rayon`) for CPU-bound tasks.

---

## 4. Mandatory Agent Verification Loop
Before presenting any code changes as complete, you MUST run and pass:
1. `cargo check --all-targets` (verify compilation and types)
2. `cargo clippy --all-targets -- -D warnings` (enforce idiomatic lints and catch subtle bugs)
3. `cargo test` (verify all unit and integration tests pass)

If any command fails, fix the root cause and re-run until all three pass cleanly.

---

## 5. Code Review Summary Format
Whenever you finish implementing a feature or fix, provide a brief **Reviewer Note** tailored for a C programmer:
- **Memory & Ownership:** Briefly explain where heap allocations occur and how ownership flows across key structs.
- **Unsafe & Error Audit:** Confirm `0 unsafe blocks added` (or explain any required `unsafe` FFI boundary) and confirm all errors are propagated via `Result`.
- **How to Verify:** State the exact `cargo test` or CLI command to run to verify behavior.
