# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.3] - 2026-12-27

### Documentation

- Textbook pass: limitations section, measured worked example
  (`examples/worked_example.rs`), corrected complexity (bit-plane
  products, packing overhead vs log2(3)), fixed truncated version
  history, cross-links to sibling crates. `transpose` no longer uses
  `unwrap` internally. No API or behaviour changes.

## [0.3.2] - 2026-12-25

### Documentation

- README: install instructions, the latest version, and a version history.

## [0.3.1] - 2026-12-25

### Changed
- Matrix and matrix-vector multiplication now work on bit planes, sixty-four trits at a time. The results are the
  same; the arithmetic per multiply is much less work.
- `TernaryMatrix::matmul` checks the size of the result before it multiplies, so an oversized product can no longer
  wrap. It used to wrap silently and return wrong entries.

### Compatibility
- The public API is unchanged. `cargo semver-checks` against 0.3.0 reports that no version bump is required beyond
  this one: 208 checks pass.

[0.3.1]: https://github.com/SuperInstance/ternary-types/compare/v0.3.0...v0.3.1
