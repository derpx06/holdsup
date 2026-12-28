# Releasing

A published version can't be replaced on npm, PyPI or crates.io, and Go keeps what it has once seen. So each step starts only when the one before it is right.

The version is in `Cargo.toml`, `frontends/rust/Cargo.toml`, `frontends/typescript/package.json` with its lock file, and `frontends/python/pyproject.toml`.
They have to be the same. Below it is `0.1.0`.

## Once

- Accounts on [npm](https://www.npmjs.com), [PyPI](https://pypi.org) and [crates.io](https://crates.io).
- On npm, the organization `holdsup`. The engine packages are `@holdsup/linux-x64` and so on, and only its members can publish them.

## Each release

1. All checks on `main` are green on Linux, macOS and Windows.
2. Push the tag: `git tag -m "holdsup 0.1.0" v0.1.0 && git push origin v0.1.0`. The `release` workflow builds the files for six systems and leaves them in a draft release.
3. Download all files of the draft into an empty folder outside the repository, such as `~/holdsup-release`, and try them on an empty project.
4. Publish the draft release on GitHub.
5. npm, the engines first, because the library asks for them:

   ```sh
   cd ~/holdsup-release
   for f in holdsup-linux-*.tgz holdsup-darwin-*.tgz holdsup-win32-*.tgz; do npm publish "./$f" --access public; done
   npm publish ./holdsup-0.1.0.tgz
   ```

6. PyPI: `uvx twine upload ~/holdsup-release/*.whl`
7. crates.io: `cd frontends/rust && cargo publish`
8. Go: `git tag -m "holdsup for Go 0.1.0" frontends/go/v0.1.0 && git push origin frontends/go/v0.1.0`
9. Install each from its registry in an empty folder, run `holdsup init`, and check one contract.
10. Change the install steps in `README.md` and on the website, which say that nothing is on a registry yet.
