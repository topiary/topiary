# Topiary Book

## Getting started

The Topiary Book is an [mdBook](https://rust-lang.github.io/mdBook)
book. It is rendered to HTML as part of the [Topiary website](https://github.com/topiary/www)'s
CI process and published when changes are merged to `main`.

For local development, mdBook is included in the Nix devshell and can be
run in `serve` mode, from this directory, which spins up a local server
and reflects the book content on the filesystem:

```console
$ cd docs/book
$ nix develop
$ mdbook serve
```

### Manpages

The Topiary CLI chapters are also rendered into the `topiary(1)`
manpage, by the [`mdbook-madman`](https://github.com/topiary/mdbook-madman)
renderer, which is included in the devshell. The chapters that it
includes, and how they map onto the manpage's sections, are set in the
`[output.madman]` table of `book.toml`. When changing those chapters (or
that table), check the manpage too:

```console
$ mdbook build
$ man -l book/madman/topiary.1
```

As the book has more than one output, `mdbook build` and `mdbook serve`
write each to its own subdirectory of `book`, with the HTML in
`book/html`. The renderer is optional, so the HTML can be built without
it.

Please keep the style guide (below) in mind when making changes, to help
ensure consistency.

## Style guide

This is not part of the Topiary Book, but exists to try to document a
consistent style for future changes. These are not intended to be
prescriptive rules, but exist as guidelines to keep the Topiary Book
better maintained.

The following are in alphabetic order:

### Admonitions

Use GitHub-flavoured Markdown admonitions, which mdBook renders as
styled boxes (and which are labelled by type in the manpages):

```markdown
> [!NOTE]
> Here is the note text.
```

Choose the type by what the reader needs from it:

- `NOTE`: information worth knowing, even when skimming;
- `TIP`: optional advice, to do something better or more easily;
- `IMPORTANT`: information needed to succeed;
- `WARNING`: something that needs attention, to avoid problems;
- `CAUTION`: the risks or negative outcomes of an action.

Don't use mdBook's legacy `<div class="warning">` markup.

### Capture names

The Tree-sitter query syntax `@foo` is a **"capture name"**, or
"capture" where the context makes the elision obvious.

### English

The Topiary Book is mostly written in British English, but this dialect
is not mandated; American or other dialects of English are perfectly
acceptable and can be intermixed.

### Formatting formatting queries

Formatting queries ought to be formatted in the same way as Topiary
formats them (with the `tree_sitter_query` formatting queries). As of
writing, this is Algol-style indentation, rather than Lisp-style.

(This may change; see issue #828.)

### Formatting queries

The queries used to define formatting rules should be referred to as
**"formatting queries"**. Using "rules" or "styles", etc. can confuse
what is Topiary's core mechanism.

### Inline code formatting

Use inline code formatting, with backticks, only for code and
code-adjacent text. For example, `topiary` would specifically be the
Topiary CLI binary, rather than Topiary as a concept.

### Line wrapping

The Topiary Book's markdown files are mostly wrapped to 72 columns. This
is not strictly necessary, but it aids reading in a terminal emulator.

### Nix

**"Nix"** is capitalised (unless it is referring to the binary, in which
case it's `nix`). All other Nix-related concepts should be treated as
normal words (i.e., lowercase, unless they start a sentence), unless
they are idiomatically capitalised elsewhere. For example:
**"nixpkgs"**, **"flake"**, **"devshell"**, etc.

### Single and multi-line

Use **"single-line"** and **"multi-line"** (i.e., hyphenated), rather
than spaced or juxtaposed.

### Title case

The Topiary Book uses sentence case, rather than title case, for
headings.

### Tree-sitter

It's **"Tree-sitter"**, not "Tree Sitter" or "tree-sitter", etc.

### Tree-sitter grammars

The Topiary Book uses **"Tree-sitter grammar"**, rather than
"Tree-sitter parser". "Tree-sitter" can be omitted where the context
makes the elision obvious.

### Unordered lists

Use `-` as the unordered list markup, rather than `*`.
