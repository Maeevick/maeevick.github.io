# maeevick.com

![site](https://github.com/Maeevick/maeevick.github.io/actions/workflows/site.yml/badge.svg)
![License](https://img.shields.io/badge/License-MIT%20%2B%20CC%20BY--NC--SA%204.0-blue.svg)

Personal site of Aurel Estoup (Maeevick): **AI in production. Safely.** The AI Agents Safety Review offer, its free founder checklist, and soon the goblin universe again.

https://www.maeevick.com

## Repository layout

```
site/              the website: Leptos 0.8 (islands), Tailwind CSS v4, generated as static HTML
  src/             pages, layout, post-processing of the generated pages, the local static server
  style/           Tailwind entry and design tokens
  assets/          fonts (Space Mono, SIL OFL), images, favicon, the checklist PDF
  ci/              browser-side checkers for CI: Lighthouse, html-validate (npm lockfile)
grimble-running/   Rust + Bevy game, built to WebAssembly
trix-blasting/     Rust + Bevy game, built to WebAssembly
tools.mk           CI tools pinned by version and SHA-256
Makefile           repository-wide gates: secrets, workflows
```

## Getting started

Prerequisites: Rust (the toolchain pinned in `site/rust-toolchain.toml` installs itself through rustup) and [cargo-leptos](https://crates.io/crates/cargo-leptos) 0.3.13.

```sh
cd site
make help      # every target, one line each
make dev       # edit with live reload on http://127.0.0.1:3000
make check     # format, lockfile, clippy (server and WebAssembly), tests
make preview   # build the static site into target/dist and serve it like GitHub Pages on :8080
```

Pages without an island ship no JavaScript. Every page works with JavaScript disabled.

## Pipeline

`.github/workflows/site.yml` runs on every pull request and push to `main`, and every Monday:

| Stage | What |
|---|---|
| workflows, secrets, check, audit | actionlint and zizmor, gitleaks on the full history, the `make check` gate, cargo-deny and npm audit |
| build | once: verified tools, `cargo leptos build`, static generation, then artefacts reused by every later stage |
| scan, smoke | HTML validation, internal links, CycloneDX SBOM; pages answer 200 with no script and carry their social cards |
| deliver, deploy, live | `main` only: build provenance attestation, GitHub Pages after a manual approval, then a smoke test and Lighthouse (0.95+, mobile and desktop) on the live site |

Actions are pinned by commit SHA, tools by SHA-256, npm by lockfile; new versions wait 7 days before adoption (Dependabot keeps them current). Every stage is a `make` target, so it runs the same way locally.

## License

- **Code** (Rust, Makefiles, workflows): [MIT](LICENSE)
- **Creative content** (texts, stories, lore, images): [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)
- **Space Mono** font: [SIL Open Font License 1.1](site/assets/fonts/OFL-SpaceMono.txt)

Questions? Open an issue or reach out on [LinkedIn](https://www.linkedin.com/in/aurel-estoup/).
