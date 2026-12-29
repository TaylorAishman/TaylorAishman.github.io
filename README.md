# TaylorAishman.github.io

Personal site: projects, updates, writing and resume. The pages are plain HTML. The keys, command palette and theme switch are Rust, compiled to WebAssembly.

| Path | Contents |
| --- | --- |
| `posts/` | One Markdown file per post |
| `templates/home.html` | The text of the home page and the resume |
| `templates/page.html` | The frame that all pages share |
| `press/` | The generator: it writes the pages and the Atom feed |
| `site/site.css` | Layout, and a print style that prints only the resume |
| `site/logo.svg` | The seal: a three-circuit labyrinth around the initials, on a cell grid. `favicon.svg` has the initials only. The page draws the mark and the tab icon in the colors of the current theme |
| `site/phosphor/` | The Phosphor design system: copies of `tokens.css` and `components/bundle.css`. Do not edit them here |
| `src/lib.rs` | The interactive layer |
| `build.sh` | Builds the site into `dist/`. It installs `wasm-bindgen` if it is missing |

## Add a post

Add a file to `posts/` with the name `YYYY-MM-DD-short-name.md`:

```markdown
---
title: Buttons select pages
summary: One sentence for the lists and the feed.
project: ESP32-DesktopTerminal
version: v0.1.0
draft: true
---

The text, in Markdown.
```

- `title` and `summary` are necessary. The other lines are optional.
- With `project`, the post goes to Updates, and the project card links to its latest post. Use the name on the card. Without `project`, the post goes to Writing.
- `version` marks a release.
- `written` is for a post about an earlier date: the file name has the date of the event, and `written: YYYY-MM-DD` shows the day of writing.
- `draft: true` keeps the post off the site. The file is still public in this repository.
- Put images in `site/media/` and use `![text](/media/name.png)`.

A section with no posts does not show on the site.

## See it locally

```sh
./build.sh --drafts
python3 -m http.server --directory dist
```

Then open <http://localhost:8000>. A push to `main` builds and deploys the site with GitHub Actions.

Keys: a number goes to the tab with that number, `space` opens the guide, `:` or `ctrl k` opens the commands.
