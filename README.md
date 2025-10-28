# sha3-dupe-detector

Small Rust utility and library that randomly duplicates a fixed set of inspirational quotes, then detects and reports duplicates using SHA3-256 hashing.

This project is a compact demonstration of randomness, hashing, and duplicate detection. It provides a small public API and a CLI via `cargo run`.

---

## What it does

- Creates 1–3 copies of each quote from an internal list.
- Shuffles the combined list for randomness.
- Computes a SHA3-256 hash for each phrase and groups by hash to detect duplicates.
- Prints a short report showing total phrases, unique phrases, and duplicate statistics; for each repeated phrase it prints the hash, count and the original phrase.

## Library API (brief)

The crate exposes two main functions (in `src/lib.rs`):

- `pub fn generate_random_phrases() -> Vec<&'static str>`
  - Returns a shuffled Vec of phrase references with each base phrase duplicated 1–3 times.

- `pub fn analyze_duplicates(phrases: &[&str])`
  - Prints a duplicate analysis to stdout. Input: slice of string references (for example the output of `generate_random_phrases`).

Contract / behavior summary:

- Inputs: slices or vectors of `&str` referencing the phrases to analyze.
- Outputs: human-readable report printed to stdout (no return value).
- Error modes: none (the functions do not return Result); they assume valid UTF-8 & in-memory data.

## CLI usage

Build and run the small CLI that uses the library:

```bash
cargo run --release
```

```text
 Total Number Of Phrases: 18

e3b0c44298fc1c149...  - 2 times: Pay yourself first.
a87ff679a2f3e71d...  - 3 times: Where determination is, the way can be found.
f3a4e3be2c1d9876...  - 2 times: Better a little caution than a great regret.

Total Unique Phrases: 10
Duplicate Phrases: 3
Total Duplicates: 4

Output will vary each run because copies are chosen randomly and the list is shuffled.

## Library usage example

Use the crate functions directly from another Rust binary or test:

```rust
use sha3_dupe_detector::{generate_random_phrases, analyze_duplicates};

fn main() {
  // generate a randomized list with duplicates
  let phrases = generate_random_phrases();

  // analyze and print duplicates
  analyze_duplicates(&phrases);
}
```

## Notes

- The project is intentionally minimal and focused on demonstrating hashing + grouping for duplicate detection. If you plan to adapt the code to large datasets, consider streaming, incremental hashing, or persistent hash maps to limit memory use.
- If `cargo run` fails, ensure you have a recent Rust toolchain installed (`rustup show`) and that dependencies in `Cargo.toml` resolve correctly.

---

If you'd like, I can also add a small unit test that demonstrates `generate_random_phrases` produces at least as many phrases as the base set and that `analyze_duplicates` prints expected lines for a crafted input.