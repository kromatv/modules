# Contributing

A fix or a documentation change needs no issue first: open the pull request. For
a new feature, [open an issue](https://github.com/kromatv/modules/issues) before
you write the code, so that we agree on the approach.

A change to KROMA itself, its apps or its SDK goes to
[kromatv/kroma](https://github.com/kromatv/kroma).

## What is where

```
modules/<id>/     one module: module.json, server/ (Rust), ui/ (its pages), locales/, points/
modules/lib/      Rust code several modules share
package.json      the one version of @kromatv/sdk that every module is built on
```

The guides are in KROMA's repository:
[routes](https://github.com/kromatv/kroma/blob/main/docs/modules/routes.md),
[pages](https://github.com/kromatv/kroma/blob/main/docs/modules/frontend.md),
[storage](https://github.com/kromatv/kroma/blob/main/docs/modules/storage.md),
[points](https://github.com/kromatv/kroma/blob/main/docs/modules/points.md),
[tests](https://github.com/kromatv/kroma/blob/main/docs/modules/testing.md) and the
[reference](https://github.com/kromatv/kroma/blob/main/docs/modules/reference.md).

## Try a change

```bash
bun run dev modules/tv.kroma.vpn              # on a server, built again at each save
bun run check modules/tv.kroma.vpn            # manifest, types and clippy
bun run test modules/tv.kroma.vpn             # its Rust tests and its page tests
bun run test:component modules/tv.kroma.vpn   # its Rust tests as a server runs them
bun run lint
```

Without a folder, each command runs over every module. CI runs all of them on
your pull request.

## Add a module

```bash
bun run kroma create tv.kroma.notes   # writes modules/tv.kroma.notes
```

It takes the SDK and the tools from the root of the repository, so it has none of
its own. For a module you would rather keep and publish yourself, see
[your own repository](https://github.com/kromatv/kroma/blob/main/docs/setup/git-registry.md):
people add its address in KROMA and install from there.

## Send it

- One idea per pull request.
- Its title is a [conventional commit](https://www.conventionalcommits.org) with
  the module as its scope: `fix(vpn): keep the tunnel after a restart`. It
  becomes the commit, and decides the module's next version.
- Do not write a version: merging releases the modules that changed.
- Write code, comments and commits in English. Comment only what the code cannot
  say.
- A text people read is a key in `locales/`, written in English and in French.
- Add a test for what you fix or add.

A secret, such as an API key, never goes in a module.

## The SDK

Every module is built on the version of `@kromatv/sdk` in `package.json`. A pull
request moves it when a new one is released, and says what changed. When a
change needs something the SDK does not have yet, it goes to
[kromatv/kroma](https://github.com/kromatv/kroma) first.

## License

By contributing, you agree that your contributions are licensed under the
project's [AGPL-3.0-or-later](LICENSE).

You also allow the KROMA project to publish your contribution, as part of the
KROMA apps, in app stores such as the Apple App Store and Google Play, under the
terms those stores require. Some of these terms may restrict users more than the
AGPL allows, so the license alone may not cover it. You keep the copyright on
your work, and its source stays available under the AGPL.
