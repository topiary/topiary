# Building from source

Assuming you have the Topiary repository cloned locally, you can build
Topiary in two ways.

## Using Nix

To build Topiary using Nix simply call `nix build` (assuming you have
`flakes` and `nix-command` enabled).

Alternatively, the Topiary flake also has a Topiary package that doesn't
fetch and build the grammars but instead takes them from nixpkgs pinned
by the flake. To build this version use `nix build .#topiary-cli-nix`.

## Using Cargo

Building Topiary using the standard Rust build tools requires not only
those tools, but also some external dependencies. Our flake provides a
devshell that sets all required environment variables and fetches all
dependencies. To enter this devshell use `nix develop` or setup
[direnv].

If you are not a Nix user, you will need to set up all dependencies and
required environment variables. You must ensure at least `pkg-config`
and `openssl` are available.

From there use `cargo build`, as usual.

## Manpages

The `topiary(1)` manpage is rendered from the Topiary CLI chapters of
this book, by the [`mdbook-madman`] renderer. To build it with Nix, use
`nix build .#topiary-manpages`; the manpage is then in `result/share/man`.

Otherwise, with [mdBook] and `mdbook-madman` installed (both are
included in the devshell), build the book from the `docs/book`
directory:

```console
$ cd docs/book
$ mdbook build
$ man -l book/madman/topiary.1
```

To install it, copy `book/madman/topiary.1` into the `man1` directory of
any path that `man` searches; for example,
`~/.local/share/man/man1`.

[direnv]: https://direnv.net/
[mdBook]: https://rust-lang.github.io/mdBook
[`mdbook-madman`]: https://github.com/topiary/mdbook-madman
