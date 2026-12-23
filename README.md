# M. Rifqi Dzaky Azhad’s portfolio

Source of [portofolio-app-puce.vercel.app](https://portofolio-app-puce.vercel.app/), my portfolio in modelling, computer vision and medical imaging. The site uses [Vue](https://vuejs.org/) with Vue Router and is built with Vite.

## Folders

| Folder | Contents |
|---|---|
| `src/pages/` | The home page and the project page |
| `src/components/` | Parts of the pages, grouped by where they appear |
| `src/styles/` | Colours, plain elements and classes shared by several components |
| `src/assets/` | Font and background patterns used by the styles |
| `data/` | All text about me, one JSON file per topic |
| `config/` | Vite settings, header links and Vercel routes |
| `public/` | Images and files served as they are |
| `scripts/` | The build script |
| `tests/` | Checks on the built pages |

## Run

Install Node.js 22.12 or later, then run these commands.

```sh
npm install
npm run dev
```

Open [localhost:4167](http://localhost:4167/) to view the site.

## Build and test

```sh
npm run build
npm test
```

The build writes 20 HTML pages to `dist/`, so the text can be read without JavaScript. The tests check that every local link, image and file exists. The portfolio PDF is not in this repository. Put your own file at `public/assets/portfolio.pdf` before the build, or the link test fails.

## Edit

The files in `data/` are generated from my CV and website text, which are kept outside this repository. A project’s `id` sets its address. Image paths in `data/` start from `public/images/`.

## Deploy

Vercel serves a build made beforehand, and `vercel.json` turns off builds from pushes.

```sh
mkdir -p .vercel/output/static
cp -r dist/. .vercel/output/static/
cp config/vercel-output.json .vercel/output/config.json
vercel deploy --prebuilt --prod
```

## Licences

IBM Plex Sans is used under the [SIL Open Font License](src/assets/fonts/OFL.txt). Logos belong to their owners.
