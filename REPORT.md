# Keli Toolbox: status report

Written 2026-12-05, at version 0.3.0 (commit `3bd49e9`). Read this to pick the project back up.

## 1. What it is and why

Keli Toolbox (`kelitools`) is one small Rust program with three tools. It opens a page in
your browser (http://127.0.0.1:4790) or works in the terminal. It runs on Windows, macOS and Linux.

It started as **Shrinker** (version 0.2.0, 2026-11-26), which only shrank videos and photos.
On **2026-12-04** it was renamed and grew into a toolbox (version 0.3.0):

- a **Documents** tab (Markdown to Word), written in Rust;
- a **Voice** tab, which starts and shows the **Voicebox** voice studio. Voicebox used to be
  its own folder (`projects/voicebox`). It now lives in `voice/` inside this repo.

The aim is one place for the owner's everyday media, document and voice jobs.

## 2. The three tabs

| Tab | What it does | How |
| --- | --- | --- |
| **Shrink** | Makes big videos and photos smaller. Results go to a `compressed` folder next to the originals, which are never changed. Videos can be stopped and resumed, even after a restart. Photos are turned the right way up and lose their camera and GPS data. | Calls `ffmpeg` / `ffprobe`. Uses the graphics chip when it can (NVENC, Quick Sync, VideoToolbox). |
| **Documents** | Turns Markdown into Word (`.docx`). Pick `.md` files (each `.docx` is written beside it, never overwriting: `notes (2).docx`), or paste Markdown and download. Handles headings, bold, italic, strikethrough, code, links, nested and numbered lists, task lists, quotes, code blocks, tables, rules and local pictures. Raw HTML is dropped (except `<br>`). | Pure Rust: `pulldown-cmark` reads, `docx-rs` writes. |
| **Voice** | Text to speech and voice cloning in Voicebox, shown inside the tab. One click starts it. | Voicebox is a Python server on http://127.0.0.1:17493. The Toolbox only finds it, starts it, stops it and embeds its page. |

## 3. The code (`src/`)

| File | Lines | What it holds |
| --- | ---: | --- |
| `main.rs` | 333 | Entry point, help text, argument parsing, the `shrink --cli`, `md2docx` and `voice` commands. |
| `server.rs` | 334 | The local web server (`tiny_http`, 127.0.0.1 only, port 4790 and up) and its `/api/...` routes. A second launch hands its folder to the running copy. |
| `ui.html` | 695 | The whole web page (Shrink, Documents, Voice tabs), built into the binary. |
| `media.rs` | 540 | Folder scanning, settings, the job queue (videos one at a time, images in parallel), thumbnails. |
| `video.rs` | 414 | Video shrinking in 10-second chunks with stop/resume, then a lossless join into `.mp4`. |
| `image.rs` | 123 | Image shrinking to JPEG or WebP; keeps the original if the result would be bigger. |
| `tools.rs` | 182 | Finding and running `ffmpeg` / `ffprobe` (env var, next to the program, PATH, usual install spots). |
| `platform.rs` | 206 | What differs per system: file and folder pickers (zenity/kdialog on Linux), opening the browser, showing a file. |
| `docs.rs` | 553 | Markdown to Word, plus its unit tests. |
| `voice.rs` | 134 | Finding, starting, checking and stopping Voicebox. |

Other folders: `packaging/` (installers and icons), `.github/workflows/` (CI and release builds),
`voice/` (Voicebox, see section 6).

## 4. Build, run and install

### Linux (this laptop)

The Rust toolchain lives on drive D, not on the system partition:

| Link | Points to |
| --- | --- |
| `~/.rustup` | `/media/Kelib/3EDE0E57DE0E07BB4/Apps/linux-data/rustup` |
| `~/.cargo` | `/media/Kelib/3EDE0E57DE0E07BB4/Apps/linux-data/cargo` |

Build and test from the repo folder:

```sh
cargo build --release      # → target/release/kelitools (about 4 MB)
cargo test
```

How it is installed here:

| What | Where |
| --- | --- |
| The command | `~/.local/bin/kelitools` → link to `target/release/kelitools` in this repo |
| App-menu entry | `~/.local/share/applications/kelitools.desktop` (runs `~/.local/bin/kelitools %f`) |
| Icon | `~/.local/share/icons/hicolor/256x256/apps/kelitools.png` |
| `voicebox` command | `~/.local/bin/voicebox` → link to `voice/run-local.sh` |

Because the command is a link into `target/release/`, **a new `cargo build --release` updates
the installed app at once**. Running `cargo clean` breaks it until the next build.

On other Linux machines: `cargo deb` makes a `.deb` (it pulls in ffmpeg), or use the static
binary from a release.

### Windows and macOS

You do not build these by hand. Pushing a tag like `v0.3.0` runs
`.github/workflows/release.yml`, which builds everything on GitHub and attaches it to a Release:

| System | Files | Made by |
| --- | --- | --- |
| Windows | `KeliToolbox-Setup-<v>.exe` (per-user install, Start menu, optional desktop icon, "Send to" entry, PATH, offers to install ffmpeg with winget) and a portable `.zip` | `packaging/windows/kelitools.iss` (Inno Setup 6) |
| macOS | `KeliToolbox-<v>-macos.dmg` with `Keli Toolbox.app` (universal: Apple chip and Intel; no Dock icon) and a `.tar.gz` | `packaging/macos/build-app.sh`, `Info.plist` |
| Linux | `.deb` and static `.tar.gz`, for x64 and arm64 | `cargo deb` + musl targets |

`.github/workflows/ci.yml` runs `cargo test` on all three systems for every push to `main`.
Icons are made from `packaging/icons/kelitools.svg` with `make_icons.py` (needs Pillow).

## 5. Command line

```sh
kelitools                                  # open the page (Shrink, Documents, Voice)
kelitools ~/Videos                         # open the page on a folder
kelitools shrink --cli ~/Videos            # shrink in the terminal ("shrink" may be left out)
kelitools shrink --cli a.mp4 b.jpg --quality small --res 720 --codec h264
kelitools md2docx notes.md chapter2.md     # each becomes a .docx beside it
kelitools voice                            # start Voicebox and print its address
kelitools --help                           # every option
kelitools --version
```

Main shrink options: `--quality`, `--codec`, `--res`, `--encoder`, `--img-quality`,
`--img-format`, `--img-size`, `--only videos|images`, `--port`, `--no-browser`.
Ctrl+C stops; the same command again carries on. The README has the full table.

## 6. The `voice/` folder (Voicebox)

`voice/` is **Voicebox 0.6.0** by Jamie Pine (MIT, https://github.com/jamiepine/voicebox),
brought in with `git subtree --squash` from upstream commit `8af7efe`.

How the Toolbox finds it (`src/voice.rs`):

1. A folder with `run-local.sh` (or `run-local.ps1` on Windows) **and** `backend/venv`: in
   `$KELITOOLS_VOICE_DIR`, or `voice/` next to the program, or two levels up (so a build in
   `target/release/` finds this repo's `voice/`).
2. Otherwise the installed Voicebox app (Windows: `%LOCALAPPDATA%\Voicebox`, Program Files;
   macOS: `/Applications/Voicebox.app`).

Local changes on top of upstream (all in git history):

| Commit | Change |
| --- | --- |
| `3cf7487` | Run on Linux as a local web app (upstream has no Linux build): `run-local.sh` and `LOCAL-LINUX.md`. |
| `1a763c3` | `VOICEBOX_WATERMARK=0` turns off Chatterbox's hidden Perth watermark. `run-local.sh` sets it (owner's request, 2026-11-13). |
| `7cf2dc2` | Models page no longer goes blank when the model list fails to load: the slow cache scan runs off the event loop, and the page shows an error with a Retry button. |
| `abc6689` | Adds 4 upstream files the import had skipped (they matched `voice/.gitignore`). |
| `9d40433` | Restores upstream executable bits on `voice/scripts/*.sh`. |

Not in git (ignored, on drive D): `voice/backend/venv` (CPU PyTorch, about 2.2 GB),
`voice/node_modules`, `voice/frontend` (the built web page). Voices, the database, generated
audio and models live on **ORICO-1TB** under `/media/Kelib/ORICO-1TB/voicebox/`.
`voice/LOCAL-LINUX.md` explains how to rebuild the venv and the web page from scratch.

### Taking a newer Voicebox

```sh
git subtree pull --prefix=voice https://github.com/jamiepine/voicebox main --squash
```

Then fix any conflicts with the local changes above, and rebuild the web page (and the venv
if `requirements.txt` changed) as `voice/LOCAL-LINUX.md` says.

## 7. Known gotchas

- **Word list numbering.** `docx-rs` always writes its own decimal list as numbering id 1.
  So our bullet list is id 101, the numbered list is 102, and each numbered list that needs its
  own start number gets a new id after that (`src/docs.rs`). Don't change these to small numbers.
- **Word tables get equal-width columns.** A table with one long text column comes out narrow
  and tall in Word. For long text, use paragraphs or quotes instead of a table (a future fix:
  size columns by their content).
- **Voice on Linux needs ORICO-1TB.** `run-local.sh` stops with a message if
  `/media/Kelib/ORICO-1TB/voicebox` is missing. The ORICO path is written into the script, so on
  another machine it must be edited.
- **No Windows launcher script.** `voice/run-local.ps1` does not exist. On Windows and macOS the
  Voice tab only works with the official Voicebox app installed.
- **The Voice log** goes to `/tmp/kelitools-voice.log` (the system temp folder). Look there when
  Voicebox doesn't start.
- **Recording a voice to clone** works best with "Open in its own tab": browsers only give the
  microphone to the page you are on.
- **Stopped videos** can have an audio gap of about 1/20 s at the stop point.
- **AMD graphics on Linux** (VA-API) is not supported; it falls back to the processor.
- **Installers are unsigned.** Windows shows "Windows protected your PC"; macOS needs right-click → Open the first time.
- **`voice/.gitignore` has Windows line endings** (as upstream has it), so git shows it as binary in diffs. Harmless.
- **Version 0.3.0 has no tag yet.** Only `v0.2.0` (Shrinker) exists, so there are no 0.3.0 installers.
- **The GitHub repo is private.** The README's download links (`github.com/kelibst/kelitools/releases`)
  only work for people you give access to. Release builds on a private repo also use your
  GitHub Actions minutes. The old public `kelibst/shrinker` repo (with the 0.2.0 installers)
  is kept as the git remote `shrinker`.
- `target/` is about 950 MB on drive D (debug, release and two cross-build folders).
  `cargo clean` frees it, but see the install note in section 4.

## 8. Version history

| Date | Commit | What |
| --- | --- | --- |
| 2026-11-26 | `5153347` | **Shrinker 0.2.0** (tag `v0.2.0`): shrink videos and images with ffmpeg on Windows, macOS and Linux. Published on the public `kelibst/shrinker` repo. |
| 2026-12-04 | `d3aeaf4` | Voicebox imported into `voice/` (squashed subtree). |
| 2026-11-13 / 12-04 | `3cf7487`, `1a763c3`, `7cf2dc2`, `abc6689`, `9d40433` | The local Voicebox changes (section 6). The first two were written in the old `projects/voicebox` repo and carried over. |
| 2026-12-04 | `3bd49e9` | **Keli Toolbox 0.3.0**: renamed from Shrinker; Documents and Voice tabs; `md2docx` and `voice` commands. Old Shrinker flags still work. |

## 9. Next steps

The owner wants more document ("Word") tools in the Documents tab. Ideas that fit the current code:

- **Word → Markdown** (the reverse of today's tool).
- **Markdown → PDF**, or Word → PDF.
- **Table columns sized by their content** in the Word output (see section 7).
- A **style choice** for the Word output (fonts, heading colours, page size A4/Letter), now fixed in `src/docs.rs`.
- **Several Markdown files into one Word document**, with a table of contents.
- Tag `v0.3.0` so the release workflow builds 0.3.0 installers (decide first whether releases
  should come from the private `kelitools` repo or the public `shrinker` one).

Each new tool should follow the current pattern: logic in its own `src/*.rs` file with unit tests,
a route in `server.rs`, a section in `ui.html`, and a terminal command in `main.rs`.

## 10. What was checked for this report (2026-12-05)

| Check | Result |
| --- | --- |
| `cargo build --release --locked` | Builds clean (about 46 s; rustc 1.100.1, cargo 1.100.1) |
| `cargo test --locked` | 9 tests, all pass |
| `kelitools --version` | `kelitools 0.3.0` |
| `kelitools md2docx` | Wrote `.docx` files, including a 24-page script with tables, quotes and line breaks |
| `~/.rustup`, `~/.cargo` links to drive D | Present |
| `~/.local/bin/kelitools` link, app-menu entry, icon | Present |
| `voice/backend/venv`, `voice/frontend` | Present (not in git) |
| Tracked files | 663; largest is a 4.2 MB Voicebox logo PNG; no venv, models, `target/`, `.env` or keys in any commit |

Not checked: the Voice tab end to end (needs ORICO-1TB and a running Voicebox), the shrink
tools on real media, and the Windows/macOS installers (built only by GitHub Actions).
