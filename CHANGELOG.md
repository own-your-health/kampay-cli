# Changelog

## 0.1.1

- Built on cli-common v0.60.0. On macOS `self-update` installs the
  release-signed build of a version when there is one. When there is none,
  it re-signs the repository's build with the Apple Development identity
  when the keychain has one, else `pk-cli-codesign`.

## 0.1.0

- The standard surface: `config` (the `biller` key), `info`,
  `completions`, `self-update`. No reader yet; `docs/api.md` records the
  site and the route so far.
