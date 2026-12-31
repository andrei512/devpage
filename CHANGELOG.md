# Changelog

What changed in each released version of devpage, newest first. The four
crates — `devpage`, `devpage-core`, `devpage-design` and
`devpage-extension-api` — are released together at the same version.

## 0.3.5 — 2026-12-31

- **`devpage video` works on Linux.** Chrome has no AAC encoder there, so the
  recording stopped before it started; on Linux the sound is now Opus. macOS
  and Windows still record AAC
  ([Making a video](docs/boxes/viewer/share/making-a-video/README.md)).

## 0.3.4 — 2026-12-01

- **A server without the version bar.** `DEVPAGE_VERSION_BAR=off` makes
  `devpage server` hide the version menu, the download button and the banner
  on an old version from every page; each version's link and download still
  answer ([Environment](docs/boxes/viewer/share/server/reference/README.md#environment)).
- **Install from devpage.ai.** The install command is
  `curl -fsSL https://devpage.ai/install.sh | sh`, or
  `irm https://devpage.ai/install.ps1 | iex` on Windows
  ([Installing](docs/installing.md#install-it)).
- **Installs on a slim Linux.** The macOS and Linux binaries are packed as
  `.tar.gz`, so installing no longer needs `xz`.
- **Voice and Fast work as one partner** in a live session: Fast delegates by
  sharper rules and draws only when showing helps.

## 0.3.3 — 2026-11-09

- **Install without compiling.** Each release has prebuilt binaries for macOS
  (Apple silicon and Intel), Linux (x86-64 and ARM) and Windows, and one
  command installs them: a `curl … | sh` script on macOS and Linux, a
  PowerShell one on Windows ([Installing](docs/installing.md#install-it)).
- **Told when a newer devpage is out.** Serving on your machine, `devpage
  check` and `devpage pdf` print one line with the command that updates
  devpage when a newer release is out. They ask GitHub at most once a day;
  `DEVPAGE_NO_UPDATE_CHECK` turns it off
  ([Staying up to date](docs/installing.md#staying-up-to-date)).

## 0.3.2 — 2026-11-04

- **One menu on a phone.** The navbar's links join the navigator: on a screen
  860px wide or less one menu button at the top left opens the navbar's
  links, then search and the sidebar, or a doc's outline.

## 0.3.1 — 2026-11-04

- **devpage on a phone.** On a screen 860px wide or less every page opens on
  its content: the sidebar, or a doc's outline, slides in from a toggle at the
  top left and closes on a followed link, a touch beside it or Escape; `/` and
  ⌘K open it to search. Type, code and tables fit the width, a diagram stays
  readable and scrolls sideways, and a deck turns on a swipe or a tap. Print
  and PDF are unchanged.
- **Search lists a page once.** A page found by its title no longer repeats
  its top section as a second hit.

## 0.3.0 — 2026-11-04

- **Code reference.** A site with `extensions: code:` gets pages
  for its code under `reference/`, read with tree-sitter: crates, modules,
  types, functions and their members, with a sidebar navigator. Links into
  it are checked, search finds it, a save re-reads one file, and nothing is
  written to disk. Rust is the one language so far; a `query` file in
  `devpage.yml` replaces the built-in query.
- **A page for missing addresses.** A browser gets a 404 page in the site's
  frame — the site's own `404.md` when there is one. Agents and curl get
  `nothing at <address> — did you mean …?`. `devpage check` checks `404.md`.
- **The CLI for agents.** Exit codes: 0 done, 1 the document has problems,
  2 devpage couldn't run. `check --json` and `publish --json` print problems
  as one line of JSON; with `--json` an error is JSON on stderr.
  `devpage png` draws a design or a slide to a file with no server running.
- **A first run that works.** A folder with no `devpage.yml` says which file
  to name. `--help` describes every argument and ends with examples;
  `--root` is accepted only by the commands that read documents.
- **Readable dark theme.** The current sidebar entry and the selected search
  result keep readable contrast.
- **Native extensions, first cut.** A site, doc or deck can enable a
  separately built Rust library under `extensions`; it adds to pages, draws
  embeds, shows its own file type, answers its own address and highlights its
  language, for serve, check and PDF. Publishing such a document is refused.
  `devpage-extension-api` is the crate a library builds against.

## 0.2.5 — 2026-10-30

- **devpage runs on Windows.** Install, serve, check, publish, PDFs, slide
  PNGs and videos work on Windows; CI checks every change on Windows as well
  as Linux. Designs drawn on the GPU are tested by hand, since CI's Windows
  machines have none.
- **Paths read the same everywhere.** Page addresses, names, comments and
  `devpage check` always join folders with `/`.
- **Videos record their sound at 48 kHz.**

## 0.2.4 — 2026-10-30

- **Server metrics and a benchmark.** `devpage server` serves Prometheus
  metrics on their own port (`DEVPAGE_METRICS_PORT`). A version's problems
  are found once, the search index is built on the first search and capped at
  256 MB, and at most `DEVPAGE_MEMORY_CACHE_VERSIONS` versions are held in
  memory.
- **Faster saves on big sites.** Search keeps what is published between
  saves and loads each document once a pass: on a 5,000-page site a save
  re-indexes in about 19 ms, down from 450 ms.
- **Edits cost what they change.** An edit in a design's frame no longer
  grows with how many siblings it has, whatever the frame's layout.
- **A broken design keeps its last good drawing** until it can be drawn
  again.
- **Slide PNGs show neither comments nor problems.** A deck redraws its slide
  PNGs when an image or font its designs use is added or removed.
- **Links and search see widgets.** `devpage check` and search read a page as
  it is shown, so a link to a widget's heading lands and search finds it.
- **A path outside the served folder is refused.** A link leading out of it is
  reported as broken and never shows the file's absolute path.
- **Comments:** a comment on a missing page is refused, and so is a blank
  author.
- **Fix:** on the GPU, a design's images no longer vanish from tiles redrawn
  after an edit.
- **Internals:** the target-architecture migration — deeper modules with
  clearer names (`design`, `png`, `compositor`, `watch`, `published`, …) —
  and a browser test suite that runs in a fraction of the time.

## 0.2.3 — 2026-10-28

- **Server mode.** `devpage server` hosts published documents: `devpage
  publish` uploads one and gives back a link, and every version is kept, with
  a version menu and a banner on old versions. Comments live in SQLite and
  carry across versions. The CLI has kubectl-style contexts, `list`,
  `versions`, `comments`, `download` and `delete`, with `--json`. Deployment
  files are in `deploy/server/` and `deploy/bundled/`.
- **Designs have no size limit.** The 16,384-pixel cap is gone. The canvas
  paints only what is on screen, in tiles, and stays sharp at any zoom, on the
  GPU and without one. An edit repaints only the tiles it touches, in the
  browser and in the server, and a design's PNG is written band by band in
  bounded memory.
- **Keyed nodes.** A node keeps its identity across inserts and reorders, so
  an edit — inserting at the top of a list among them — updates only what it
  changed. A save resolves again only what it reached.
- **The sidebar lists each page once**, at its highest listing; a page listed
  again lower down, or a link back to a parent, is left out of the sidebar.
- **The front page** drops the open-by-link box.
- **Internals:** a pure `devpage-core` crate with ports only where adapters
  vary, and faster gates — CI now runs fmt, clippy and the tests on every pull
  request.

## 0.2.2 — 2026-10-27

- **Fonts in designs:** `<Text font="…">`, with names mapped to files in
  `themes.yml`'s `fonts:`; a design can use several.
- **Fix:** a design in a tab other than the first now draws when the tab
  opens.

## 0.2.1 — 2026-10-27

- **Themed designs:** `themes.yml` gives a design light and dark colours; an
  embed follows the page's theme and has its own switch.
- **Diagrams drawn by the server**, and a broken Mermaid diagram is reported
  by `devpage check` and the page's problems bar.
- **The sidebar and search:** a collapsible sidebar that remembers what was
  opened, and search across every document.
- **Faster pages:** content-addressed files, one round trip, one swap path,
  fast slide PNGs and a lean watcher that watches only what is in sight.
- `--no-comments` for a read-only public site.
- The narrator takes an audience, goal, tone, pronunciations and a delivery
  per slide.

## 0.2.0 — 2026-10-26

- **Designs:** UI drawn as code, on a GPU canvas and as a PNG.
- **Widgets:** React components in Markdown.
- **`devpage video`:** a deck narrated and recorded to mp4, with speaker
  notes and slide PNGs.
- The navbar, a logo, the light/dark switch and the comment mode switch.
- A slow external link is no longer reported broken on its first try.

## 0.1.0 — 2026-10-25

The first release: sites, docs and slides from Markdown; comments; link
checking; PDF; deploying.
