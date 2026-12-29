---
title: How this site works
summary: Plain HTML pages, a small generator in Rust, and a keyboard layer in WebAssembly.
draft: true
---

This site is a set of plain HTML files on GitHub Pages. It has no server code, no JavaScript framework and no tracking scripts.

## Pages

Each post is a Markdown file. A small Rust program reads the files and writes the pages, the archives and the Atom feed. A bad date, an unknown project or a missing title stops the build, so the error does not reach the site.

## Keyboard layer

The keys, the command palette and the theme switch are Rust, compiled to WebAssembly. Push `space` to see the keys. The pages stay readable if this layer does not load.

## Design

The type, colors and components come from Phosphor, a design system that keeps the discipline of a terminal on a pixel canvas: square corners, one grid and a key for each action.

The seal at the top of the home page is a labyrinth on a grid of 35 cells. It has one path and no branches. The path ends at the initials.
