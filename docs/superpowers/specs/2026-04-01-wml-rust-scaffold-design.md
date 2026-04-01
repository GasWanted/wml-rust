# wml-rust: Why Machines Learn in Rust

## Purpose

A learning-focused project implementing the concepts from *Why Machines Learn* by Anil Ananthaswamy, chapter by chapter, in Rust. The goal is to deeply understand the math behind ML algorithms by building them from scratch.

## Project Structure

Cargo workspace with per-chapter binary crates. No shared library crate.

```
wml-rust/
├── Cargo.toml                    # workspace root ([workspace] only, no [package])
├── .gitignore
├── ch01_linear_regression/
│   ├── Cargo.toml                # standalone binary crate
│   └── src/main.rs
├── ch02_gradient_descent/
│   ├── Cargo.toml
│   └── src/main.rs
├── ...future chapters added incrementally
```

## Key Decisions

- **Workspace root** defines `[workspace]` with a `members` list. Individual chapters are run via `cargo run -p ch01_linear_regression`.
- **Early chapters (approx ch01–ch06)** hand-roll all math: vectors as `Vec<f64>`, matrices as `Vec<Vec<f64>>`, manual dot products, transposes, gradient computation, etc.
- **Later chapters** (neural nets, backprop, deep learning) switch to `nalgebra` or `ndarray` when hand-rolling becomes impractical. Each chapter adds these as dependencies in its own `Cargo.toml`.
- **Each `main.rs`** is a self-contained demo: generates or loads data, runs the algorithm, prints results. No code sharing between chapters.
- **Chapter naming** follows book progression: `ch01_`, `ch02_`, etc. with a descriptive suffix for the core topic.
- **No plotting initially** — just printed numerical output. Individual chapters can add `plotters` later if desired.
- **No shared crate.** Duplication of simple helpers (dot product, etc.) across early chapters is intentional — re-implementing reinforces learning. A shared crate can be extracted later if duplication becomes painful.

## What Gets Scaffolded

- Workspace root `Cargo.toml`
- `.gitignore` (standard Rust)
- `ch01_linear_regression/` with stub `Cargo.toml` and empty `main.rs`
- Git repository initialized

## Out of Scope

- Pre-building all chapter crates (added as you work through the book)
- Plotting / visualization
- CI/CD
- Publishing as a crate
