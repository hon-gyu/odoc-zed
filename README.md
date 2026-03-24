# odoc-zed

A [Zed](https://zed.dev) extension that adds support for OCaml [odoc](https://ocaml.github.io/odoc/) documentation files (`.mld`).

`.mld` files are standalone documentation pages written in the odoc markup language, used alongside OCaml projects to produce richly structured documentation with cross-references, code blocks, and inline formatting.

## Features

- Syntax highlighting for `.mld` files (headings, markup, references, tags, etc.)
- OCaml language injection in `{[ ... ]}` code blocks
- Language-specific injection in `{@lang[ ... ]}` tagged code blocks

## Grammar

Uses [tree-sitter-odoc-mld](https://github.com/manenko/tree-sitter-odoc-mld) by manenko.

## Install

This extension is not published in Zed's extension marketplace. Clone this repo and [install as a dev extension](https://zed.dev/docs/extensions/developing-extensions#developing-an-extension-locally).
