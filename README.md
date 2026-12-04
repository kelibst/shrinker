# Keli Toolbox

**Everyday media, document and voice tools in one small program** (`kelitools`), from a
page in your browser or straight from the terminal. It runs on **Windows, macOS and Linux**.

| Tab | What it does | Built with |
| --- | --- | --- |
| **Shrink** | Makes big videos and photos small (CapCut exports, phone videos, screen recordings, photos) | Rust + [ffmpeg](https://ffmpeg.org) |
| **Documents** | Turns Markdown into Word (`.docx`): pick `.md` files, or paste Markdown and download | Rust only |
| **Voice** | Text to speech and voice cloning in the [Voicebox](https://github.com/jamiepine/voicebox) studio, shown right in the page | Voicebox (Python engine, in `voice/`) |

The Toolbox itself is one Rust program of about 4 MB. The voice studio needs large AI
models and a Python engine, so it is a separate, optional install (see [Voice](#voice)).

## Shrink

- **Stop any time and carry on later**, even after closing it or restarting the computer.
  At most the last ~10 seconds of video work are redone.
- **Originals are never changed.** Results go into a `compressed` folder next to them.
- **Fast:** uses the computer's graphics chip for video when it can (Intel Quick Sync,
  NVIDIA NVENC, Apple VideoToolbox), and shrinks several photos at once.
- **Photos come out the right way up** (the phone's rotation is applied), with camera and
  **GPS location data removed**. Transparent images stay transparent.
- Damaged, empty or unsupported files are flagged with a plain reason and skipped. One bad
  file never stops the rest.

Typical results: a 166 MB phone video becomes about 62 MB, and a 4.6 MB photo becomes about
1.7 MB, with no visible difference at the default settings.

## Documents

**Markdown → Word.** On the **Documents** tab:

- **Pick Markdown files…**: each `.md` becomes a `.docx` beside it. The Markdown file is
  never changed, and an existing Word file is never overwritten (`notes (2).docx` instead).
- **Paste Markdown**: paste text (from a chat, a README, notes) and download it as `.docx`.

Headings (as real Word headings, so the navigation pane works), **bold**, *italic*,
~~strikethrough~~, `code`, links, bullet and numbered lists (nested, and numbered lists that
start at any number), task lists, quotes, code blocks, tables, horizontal rules and pictures
(PNG, JPEG, GIF; paths relative to the `.md` file) all come across. Raw HTML is dropped.

From a terminal: `kelitools md2docx notes.md chapter2.md`

## Voice

The **Voice** tab runs [Voicebox](https://github.com/jamiepine/voicebox) (MIT, by Jamie
Pine): paste text and turn it into speech in a stock voice (Kokoro, Qwen) or a clone of your
own voice (Chatterbox, Qwen, LuxTTS), all on your own computer. The Toolbox finds it,
starts it with one click, and shows its page inside the tab.

- **Windows and macOS:** install Voicebox from its
  [releases page](https://github.com/jamiepine/voicebox/releases/latest) and open it once.
  The Toolbox then starts it for you (it looks for the installed app).
- **Linux:** Voicebox has no Linux build, so it runs from the `voice/` folder of this repo as
  a local web app. Set it up once as [`voice/LOCAL-LINUX.md`](voice/LOCAL-LINUX.md)
  explains; the Toolbox then finds `voice/run-local.sh` next to its program (or wherever
  `KELITOOLS_VOICE_DIR` points).

From a terminal: `kelitools voice` starts it and prints its address (http://127.0.0.1:17493).
Recording a voice to clone works best with **Open in its own tab**, because browsers give
the microphone only to the page you're on.

---

## Install

Download the file for your computer from the
[**latest release**](https://github.com/kelibst/kelitools/releases/latest).

### Windows 10 / 11

1. Download **`KeliToolbox-Setup-<version>.exe`** and run it.
   - Windows may say *"Windows protected your PC"* because the installer isn't signed:
     click **More info → Run anyway**.
   - It installs just for you (no administrator password needed).
2. Leave **"Install ffmpeg now"** ticked on the last page if it's offered. It uses
   `winget` to fetch ffmpeg, which shrinking needs.
3. Open **Keli Toolbox** from the Start menu or the desktop.

The installer can also add **Keli Toolbox** to the right-click **Send to** menu (right-click a
folder or video → *Send to* → *Keli Toolbox*) and put `kelitools` on your PATH for terminal use.
To remove it, go to *Settings → Apps → Keli Toolbox → Uninstall*.

*No installer wanted?* Use `kelitools-<version>-windows-x64-portable.zip`: unzip it anywhere,
even a USB stick, and run `kelitools.exe`. Put `ffmpeg.exe` and `ffprobe.exe` next to it if
the computer doesn't have ffmpeg.

### macOS 11 or later (Apple chip or Intel)

1. Install ffmpeg. With [Homebrew](https://brew.sh): `brew install ffmpeg`
2. Download **`KeliToolbox-<version>-macos.dmg`**, open it and drag **Keli Toolbox** into
   **Applications**.
3. The first time, **right-click Keli Toolbox → Open → Open**. macOS asks because the app isn't
   notarised by Apple. After that, open it normally.

Keli Toolbox opens in your browser and has no Dock icon; use **Quit** on its page to close it.
To remove it, drag Keli Toolbox from Applications to the Bin.

### Linux: Ubuntu, Debian, Mint, Pop!_OS and other `.deb` systems

```sh
sudo apt install ./kelitools_<version>-1_amd64.deb     # use the arm64 file on ARM machines
```

This also installs ffmpeg. Keli Toolbox then appears in your applications menu. To remove it,
run `sudo apt remove kelitools`.

### Linux: any other distribution (Fedora, Arch, openSUSE…)

```sh
sudo dnf install ffmpeg            # or: sudo pacman -S ffmpeg / sudo zypper install ffmpeg
tar -xzf kelitools-<version>-linux-x64.tar.gz
sudo install -m 755 kelitools /usr/local/bin/
kelitools
```

The binary is static, so it runs on any 64-bit Linux. For the system folder picker, install
`zenity` (GNOME) or `kdialog` (KDE). Without either, Keli Toolbox asks you to type the folder
path instead.

### Phones and tablets

Keli Toolbox is a desktop program. To shrink phone videos, copy them to a computer (or open
the Toolbox's page from the computer it runs on).

---

## Use it

### In the browser (the normal way)

Open Keli Toolbox. The **Shrink** tab shows your Videos folder (Movies on macOS).

1. **Open folder…** or **Pick files…** to choose what to shrink. Tick and untick files; the
   **All / Videos / Images** tabs filter the list.
2. Choose the settings:

   **Videos**

   | Setting | Choices |
   | --- | --- |
   | File size | Smallest · **Balanced** · Best look |
   | Format | **H.265** (about half the size) · H.264 (plays on every device) |
   | Resolution | **Keep** · 1080p · 720p (portrait videos work too) |
   | Encoder | **Graphics chip** (many times faster) · Processor |

   **Images**

   | Setting | Choices |
   | --- | --- |
   | File size | Smallest · **Balanced** · Best look |
   | Format | **JPEG** (opens everywhere; transparent images become WebP) · WebP (about 30% smaller) |
   | Largest side | **Keep** · 2560 · 1920 · 1280 pixels |

3. Press **Start**. Each file shows its progress, its new size and how much it saved. The top
   shows totals, speed and time left.
4. **Stop** whenever you like. **Start** (or **Resume**) carries on from where it stopped,
   even days later. **Open output folder** shows the results.

If a photo is already as small as it can usefully get, Keli Toolbox copies the original instead
of making a bigger "compressed" file.

Opening Keli Toolbox again while it's running (another double-click, or *Send to*) just brings
up the running copy with the new folder.

### In the terminal (servers, SSH, scripts)

```sh
kelitools shrink --cli ~/Videos                  # everything in a folder
kelitools shrink --cli trip.mp4 IMG_2041.jpg     # particular files
kelitools shrink --cli ~/Pictures --only images --img-size 1920
kelitools shrink --cli /data/exports --quality small --res 720 --codec h264
```

(`shrink` may be left out: `kelitools --cli ~/Videos` works the same.)

Press **Ctrl+C** to stop, and run the same command again to carry on. The exit code is
non-zero if a file you named failed. `kelitools --help` lists every option:

| Option | Values | Default |
| --- | --- | --- |
| `--quality` | `small`, `balanced`, `high` (videos) | `balanced` |
| `--codec` | `hevc`, `h264` | `hevc` |
| `--res` | `keep`, `1080`, `720`, any short-side height | `keep` |
| `--encoder` | `auto`, `gpu`, `cpu` | `auto` |
| `--img-quality` | `small`, `balanced`, `high` | `balanced` |
| `--img-format` | `auto` (JPEG, WebP if transparent), `webp` | `auto` |
| `--img-size` | `keep`, any long-side size in pixels | `keep` |
| `--only` | `videos`, `images` | both |
| `--port` | first port to try for the page | `4790` |
| `--no-browser` | don't open the browser | |

---

## How it works

- **Videos** are encoded in 10-second chunks under `compressed/.parts/<video>/`, with a
  `state.json` recording the settings and how far it got. On restart Keli Toolbox keeps every
  finished chunk, counts their frames, and starts the original again at exactly the next
  frame. All chunks share one continuous timeline, so at the end they are joined
  byte-for-byte into the final `.mp4` (no second encode) and the chunks are deleted. A
  stopped video keeps the settings it started with; use **Start over** on it to change them.
- **Images** go through ffmpeg too: JPEG (`mjpeg`) or WebP (`libwebp`). The rotation tag is
  applied to the pixels, and all metadata is stripped.
- The page is served on `127.0.0.1` only, so nothing on your network can reach it.

Known limit: where you pressed Stop, a video's audio can have a gap of about 1/20 s. Videos
that are never stopped don't have it.

### Graphics-chip support

| System | Used when available | Notes |
| --- | --- | --- |
| Windows | NVIDIA NVENC, Intel Quick Sync | Tested on Intel Quick Sync |
| macOS | Apple VideoToolbox | Needs an Apple-chip Mac; Intel Macs use the processor |
| Linux | NVIDIA NVENC, Intel Quick Sync | AMD/VA-API isn't supported yet; uses the processor |

---

## Build from source

Needs [Rust](https://rustup.rs) and ffmpeg.

```sh
git clone https://github.com/kelibst/kelitools
cd kelitools
cargo build --release        # → target/release/kelitools (kelitools.exe on Windows)
cargo test
```

Run from `target/release/`, the Toolbox finds the `voice/` folder of the checkout.

Packaging (the CI workflow does all of this; see `.github/workflows/release.yml`):

| Package | Command | Needs |
| --- | --- | --- |
| Windows installer | `iscc /DVersion=0.3.0 packaging\windows\kelitools.iss` | [Inno Setup 6](https://jrsoftware.org/isinfo.php) |
| macOS app + `.dmg` | `packaging/macos/build-app.sh target/release/kelitools 0.3.0` | a Mac |
| Linux `.deb` | `cargo deb` | `cargo install cargo-deb` |
| Icons | `python packaging/icons/make_icons.py` | Pillow |

### Releasing a new version

1. Bump `version` in `Cargo.toml` and run `cargo build` (this updates `Cargo.lock`), then commit.
2. Tag and push: `git tag v0.3.0 && git push origin v0.3.0`
3. GitHub Actions builds every installer and publishes them on the Releases page (about 10 minutes).

---

MIT licence. Keli Toolbox calls ffmpeg as a separate program and doesn't include it; ffmpeg has
its own licence (LGPL/GPL).

### The `voice/` folder (Voicebox)

`voice/` is upstream Voicebox brought in with `git subtree` (squashed), plus a few local
commits (Linux launcher, no-watermark switch, Models-page fix). To take a newer Voicebox:

```sh
git subtree pull --prefix=voice https://github.com/jamiepine/voicebox main --squash
```

then rebuild its web page as `voice/LOCAL-LINUX.md` describes.
