# Downloads

Choose the macOS arm64 or Linux x86_64 archive and its matching `.sha256`
file from [GitHub Pages](https://averagechris.github.io/granola-cli/).
Run `shasum -a 256 -c <archive>.sha256` in the download directory before
extracting the archive and installing `granola` on your `PATH`.

For a Nix installation, run `nix profile install github:averagechris/granola-cli`.
Maintainers: see [the release workflow](release.md).
