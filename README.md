# Rifqi Azhad’s portfolio

The site has two versions built from the same data.

- `web/` draws the pages with [GPUI](https://github.com/zed-industries/gpui) on one canvas, compiled to WebAssembly.
- `src/` writes HTML pages with Maud. They load first and stay under the canvas for search engines and screen readers. `assets/app.js` shows the canvas after its first frame.

The HTML version stays open without WebGPU or WebGL2 and when the browser asks to save data. It returns when the reader presses Tab or Ctrl+F, because GPUI 0.3 has no page search or screen reader support in browsers.

## Build and preview

Use stable Rust with support for the 2024 edition. Run these commands from the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.130
./scripts/build.sh
busybox httpd -f -p 127.0.0.1:4167 -h dist
```

Open [the preview](http://127.0.0.1:4167/). Serve `dist/` at the domain root so the asset URLs and project links resolve. Start a release build in a clean output directory. For Vercel, copy `dist/` to `.vercel/output/static/` and `vercel-output.json` to `.vercel/output/config.json`, then run `vercel deploy --prebuilt --prod`. `vercel.json` stops Vercel from building pushes, because the Rust build runs before the upload.

On this machine, `./scripts/build-local.sh` builds with the project’s offline Rust toolchain. With the preview running, run `node tests/gpui.cjs`, `node tests/links.cjs` and `node tests/layout.cjs` with Playwright available and `CHROMIUM` set to a Chromium executable. `gpui.cjs` checks the canvas version. The other two check the HTML version. Run `uv run --no-project tests/test_glyphs.py` after changing text to confirm that the fonts have every character. The `wasm-bindgen-cli` version must match `web/Cargo.lock`. Serve `.wasm` as `application/wasm` with compression: the app is 11.9 MB, or 3.9 MB with gzip.

## Update the site

- Edit the selected projects, paper groups, experience and awards in `information/site/showcase.json` in the portfolio workspace. Run `node sync.js` inside the sibling document builder to refresh `public/data/`.
- Project IDs define the URLs. A paper’s optional `project` value preserves a previous project URL by pointing it to the matching paper.
- Keep visual assets under `assets/`. The typeface licence is in `assets/fonts/OFL.txt`. The illustrations come from the December portfolio.
- The build reads the general edition in the local workspace. On another machine, put the approved PDF at `assets/portfolio.pdf` before building to enable the download. This file is ignored by Git.
- Rebuild after edits. The HTML renderer lives in `src/main.rs`, its icons in `src/art.rs` and its styles in `assets/site.css`. The GPUI pages live in `web/src/home.rs` and `web/src/project.rs`, with shared colours and elements in `web/src/ui.rs`. Apply a layout change to both versions.
- `scripts/prepare_media.py` writes the GPUI fonts and the images copied from the portfolio workspace.
