# Changelog

## Unreleased

### Added

- Add persistent store and CLI over the component model (2026-12-06, `0feedd4`)

### Fixed

- enforce forbid(unsafe_code) with SPDX and replace dummy test with AAA tests (2026-12-19, `c00329b`)
- mutex poison recovery via into_inner (2026-12-08, `fb23320`)
- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `9d98609`)

### Changed

- bootloader-theme: real GRUB2 theme.txt generator/manager (2026-12-07, `c6b12a4`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `9645fa9`)
