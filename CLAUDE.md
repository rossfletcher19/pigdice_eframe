# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

A two-player Pig Dice game (roll a d6, accumulate turn points, hold to bank them, rolling a 1 forfeits the turn, first to 100 wins) built with egui/eframe 0.31. It was created from emilk's `eframe_template`, so much of the scaffolding (README second half, CI workflows, `check.sh`, `fill_template.*`, `flake.nix`) is template boilerplate. It targets both native desktop and web (WASM via Trunk).

Toolchain is pinned to Rust 1.81 in `rust-toolchain` (with rustfmt, clippy, and the `wasm32-unknown-unknown` target).

## Commands

- Run natively: `cargo run --release`
- Web dev server: `trunk serve`, then open `http://127.0.0.1:8080/index.html#dev` (`#dev` bypasses the service-worker cache in `assets/sw.js`)
- Web release build: `trunk build --release` (outputs to `dist/`)
- Format check: `cargo fmt --all -- --check`
- Lint (as CI does): `cargo clippy --workspace --all-targets --all-features -- -D warnings -W clippy::all`
- Tests: `cargo test --workspace --all-targets --all-features`; one test: `cargo test <test_name>`. Game-logic unit tests live in `src/pig_dice.rs` (`mod tests`); they drive the private `apply_roll` directly to avoid randomness.
- Check WASM compiles: `cargo check --workspace --all-features --lib --target wasm32-unknown-unknown`
- `./check.sh` runs all of the above CI-style checks (bash; needs `trunk` installed).

## Architecture

- `src/main.rs`: two `main` functions behind `cfg(target_arch = "wasm32")`. Native uses `eframe::run_native`; web mounts onto the `the_canvas_id` canvas in `index.html` via `eframe::WebRunner`.
- `src/lib.rs`: crate root (`pigdice_eframe`), exports `TemplateApp`.
- `src/app.rs`: `TemplateApp` implements `eframe::App`. It holds a `pig_dice::GameState` and is persisted between runs with serde (`eframe` `persistence` feature, `#[serde(default)]`; fields marked `#[serde(skip)]` are not saved). Still contains leftover template demo widgets (label/slider/"Increment").
- `src/pig_dice.rs`: game logic and its UI. `GameState` (two `Player`s, current player, `last_call` (the last game function run, shown in the UI's "Last function called" line), message, game-over flag) has `take_turn` (roll), `hold`, `next_player`, `reset`. The free function `pig_dice(ui, &mut GameState)` draws the game and is called from `TemplateApp::update`'s central panel. The winning score (100) and player count (2) are hard-coded.

Because `GameState` is serialized as part of app state (as RON, by eframe), it implements `Default` and uses `#[serde(default)]` so saves from older versions still load when fields are added or removed. `Player` does not, so adding a field to `Player` needs `#[serde(default)]` on that field. The `old_saved_state_...` test covers this.

`rand` only builds for `wasm32-unknown-unknown` because of the wasm-only `getrandom = { features = ["js"] }` dependency in `Cargo.toml`; keep it when changing `rand` versions.
