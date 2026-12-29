# TaylorAishman.github.io

Personal site: current projects and resume. The text is plain HTML. The keys, command palette and theme switch are Rust, compiled to WebAssembly.

| Path | Contents |
| --- | --- |
| `site/index.html` | All of the text |
| `site/site.css` | Layout, and a print style that prints only the resume |
| `site/logo.svg` | The mark: the path of the Chartres labyrinth on a cell grid. `favicon.svg` and `apple-touch-icon.png` use a smaller labyrinth. The page draws the mark and the tab icon in the colors of the current theme |
| `site/phosphor/` | The Phosphor design system: copies of `tokens.css` and `components/bundle.css`. Do not edit them here |
| `src/lib.rs` | The interactive layer |
| `build.sh` | Builds the site into `dist/`. It installs `wasm-bindgen` if it is missing |

To see it locally:

```sh
./build.sh
python3 -m http.server --directory dist
```

Then open <http://localhost:8000>. A push to `main` builds and deploys the site with GitHub Actions.

Keys: `1` to `3` go to a section, `space` opens the guide, `:` or `ctrl k` opens the commands.
