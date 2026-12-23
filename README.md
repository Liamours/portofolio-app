# M. Rifqi Dzaky Azhad’s portfolio

Source of [portofolio-app-puce.vercel.app](https://portofolio-app-puce.vercel.app/), my portfolio in modelling, computer vision and medical imaging. The site is written in Rust and drawn in the browser with [GPUI](https://github.com/zed-industries/gpui), the interface framework of the Zed editor.

## How it works

| Part | Purpose |
|---|---|
| `web/` | GPUI pages, compiled to WebAssembly and drawn on one canvas |
| `src/` | HTML pages, written with [Maud](https://maud.lambda.xyz/) |
| `assets/app.js` | Loader that shows the GPUI pages after their first frame |
| `public/data/` | Text of both versions, as JSON |
| `assets/` | Images, patterns, fonts and styles |

The HTML pages load first and stay under the canvas for search engines and screen readers. They remain visible in a browser without WebGPU or WebGL2, or with data saving turned on. Pressing Tab or Ctrl+F also brings them back, because GPUI 0.3 has no page search or screen reader support in browsers.

## Build

Install stable Rust, then run these commands from the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.130
./scripts/build.sh
```

The site is written to `dist/`. Serve that folder at the root of a domain, for example with BusyBox:

```sh
busybox httpd -f -p 127.0.0.1:4167 -h dist
```

Open [127.0.0.1:4167](http://127.0.0.1:4167/) to view it. The portfolio PDF is not in this repository, so the download button needs your own file at `assets/portfolio.pdf` before the build.

## Edit

- Change the text in `public/data/`. A project’s `id` sets its address.
- Change the GPUI layout in `web/src/home.rs` and `web/src/project.rs`. Colours and shared elements are in `web/src/ui.rs`.
- Change the HTML layout in `src/main.rs` and `assets/site.css`. Keep the two versions alike.
- Keep the `wasm-bindgen-cli` version equal to the `wasm-bindgen` version in `web/Cargo.lock`.

## Test

The browser tests need Node.js, [Playwright](https://playwright.dev/) and the site running on port 4167. Set `CHROMIUM` to use a specific browser file.

| Command | Checks |
|---|---|
| `node tests/gpui.cjs` | GPUI start, menu, history, keyboard, touch and every project page |
| `node tests/links.cjs` | Links and the PDF download without JavaScript |
| `node tests/layout.cjs` | HTML layout from 320 to 1920 pixels |
| `uv run --with fonttools tests/test_glyphs.py` | A glyph in the GPUI fonts for every character |

## Deploy

Vercel serves a build made beforehand, and `vercel.json` turns off builds from pushes.

```sh
mkdir -p .vercel/output/static
cp -r dist/. .vercel/output/static/
cp vercel-output.json .vercel/output/config.json
vercel deploy --prebuilt --prod
```

## Licences

IBM Plex Sans is used under the [SIL Open Font License](assets/fonts/OFL.txt). Logos belong to their owners.
