<p align="center"><img src="assets/icon-128.png" width="104" alt="Camallo logo"></p>

<h1 align="center">Camallo</h1>

<p align="center"><b>Paste a link, pick the quality, keep the video. For Windows, Linux and macOS.</b><br>
A built-in browser finds the videos that a link alone does not give. Written in Rust, powered by yt-dlp and ffmpeg.</p>

<p align="center">
  <a href="https://github.com/echidistanti/camallo/releases/latest"><img src="https://img.shields.io/github/v/release/echidistanti/camallo?label=version&color=6a5db0" alt="Latest release"></a>
  <a href="https://github.com/echidistanti/camallo/releases"><img src="https://img.shields.io/github/downloads/echidistanti/camallo/total?label=downloads&color=6a5db0" alt="Total downloads"></a>
  <a href="https://github.com/echidistanti/camallo/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/echidistanti/camallo/ci.yml?branch=main&label=CI&color=6a5db0" alt="CI status"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-6a5db0" alt="Windows, Linux and macOS">
  <img src="https://img.shields.io/badge/Rust-GPUI-6a5db0" alt="Built with Rust and GPUI">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-6a5db0" alt="MIT license"></a>
</p>

<p align="center">
  <img src="docs/window.png" alt="Camallo with a Video detected panel above the list: one video being read, two downloading">
</p>

<div align="center">

### Download

| | Camallo 0.10.0 |
| --- | --- |
| **Windows, installer (recommended)** | [camallo-0.10.0-windows-x64-setup.exe](https://github.com/echidistanti/camallo/releases/download/v0.10.0/camallo-0.10.0-windows-x64-setup.exe) |
| **Windows, portable** | [camallo-0.10.0-windows-x64.7z](https://github.com/echidistanti/camallo/releases/download/v0.10.0/camallo-0.10.0-windows-x64.7z) |
| **Linux, AppImage** | [camallo-0.10.0-linux-x86_64.AppImage](https://github.com/echidistanti/camallo/releases/download/v0.10.0/camallo-0.10.0-linux-x86_64.AppImage) |
| **macOS, Apple Silicon (testing)** | [camallo-0.10.0-macos-arm64.zip](https://github.com/echidistanti/camallo/releases/download/v0.10.0/camallo-0.10.0-macos-arm64.zip) |

[All releases](https://github.com/echidistanti/camallo/releases) · [What each file does](#install) · [Settings](#settings) · [How it works](#how-it-works)

</div>

> [!IMPORTANT]
> Camallo is not code signed, so the first start asks for a confirmation. On Windows press *More info → Run anyway*; on macOS [install it with three lines](#macos-from-the-terminal) and nothing is asked. It is published only here, on [GitHub Releases](https://github.com/echidistanti/camallo/releases).

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>4</h3>formats<br><sub>MP4, MKV, WebM, and MP3 for audio</sub></td>
    <td align="center" width="25%"><h3>1–4</h3>downloads at once<br><sub>with progress on every card</sub></td>
    <td align="center" width="25%"><h3>200</h3>videos per playlist<br><sub>each with its own quality</sub></td>
    <td align="center" width="25%"><h3>0</h3>accounts or telemetry<br><sub>free and open source</sub></td>
  </tr>
</table>

## The browser that finds the video

Many sites hide their video behind a player. Open the page in the built-in browser and press play: when Camallo sees the stream, a **Video detected** panel appears with a **Download** button. It listens to what the network carries, so it does not depend on how the page is written.

<p align="center">
  <img src="docs/playlist.png" width="80%" alt="A playlist of five lessons: three ready, each with its quality and a Download button, two being read">
</p>

<sub>Screenshots rendered on Linux, with made-up videos and pictures.</sub>

## Why Camallo

- **Link in, cards out.** Paste a video or playlist address and press Add. yt-dlp reads it, and every video gets its own card with thumbnail, title, duration, estimated size and its own choice of type and quality. Nothing downloads until you press Download (unless you turn on [Start at once](#settings)).
- **Playlists stay together.** A playlist becomes a group of cards, one per video, up to 200. Lists inside lists, such as the tabs of a channel, are opened as well.
- **A browser that finds the video for you.** When yt-dlp cannot read a page, the card offers the built-in browser. Open the page, play the video, and a violet **Video detected** panel appears with a Download button. Detection works on what the network carries, so it does not depend on the page's markup.
- **Formats.** MP4, MKV or WebM for video, MP3 for audio only. Quality cap of Highest, 1080p, 720p or 480p, chosen per video or for all of them at once.
- **A real queue.** One to four downloads in parallel, progress per card, a round × to cancel one, Retry, Open and Show in folder. The bin clears in one go what is finished, cancelled or failed. There is also a history of finished downloads (clearing it asks first).
- **Safe file names.** Files never overwrite each other: a clash becomes `name (1)`, `name (2)` and so on. Titles are cleaned so that Windows and Linux accept them as file names.
- **Self-maintaining.** On first run Camallo downloads yt-dlp and ffmpeg and checks their SHA-256 checksums. Later runs look for a newer yt-dlp before the first video is read (waiting at most eight seconds on a slow connection), and the window says which version it is and whether it was updated. If they cannot be downloaded, a card at the top of the list says why and offers **Try again**; links added meanwhile go ahead once the tools are ready.
- **Light or dark, in your colour.** The window follows the system, or stays light or dark if you say so, with seven accent colours to choose from; the dusty violet of the icon is the default. The title bar is drawn by the app.

## Install

### Windows

- Windows, 64-bit.
- The Microsoft Edge **WebView2 Runtime**, which powers the built-in browser. Windows 11 includes it. On Windows 10, install it from [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/) if it is missing.
- An internet connection on first run, to download yt-dlp and ffmpeg (about 30 MB).

**Installer.** Download `camallo-<version>-windows-x64-setup.exe` from the [latest release](https://github.com/echidistanti/camallo/releases/latest) and run it.

- The wizard is available in English and Italian.
- It installs for the current user only, under `%LOCALAPPDATA%\Programs\Camallo`, and does not ask for administrator rights.
- It adds a Start menu entry, an optional desktop shortcut, and an entry in *Installed apps* so that Windows can uninstall it.
- The uninstaller asks whether to remove Camallo's settings, history, yt-dlp, ffmpeg and the built-in browser's profile as well. It deletes only those items, never the whole data folder, so videos are never touched even if the download folder was set inside it. A silent uninstall keeps the data.

**Portable.** Download `camallo-<version>-windows-x64.7z` from the same page, extract it (Windows 11 opens `.7z` files natively; otherwise use [7-Zip](https://www.7-zip.org/)) and run `camallo.exe`. Nothing else is needed: the WebView2 loader is carried inside the executable.

### Linux

Download `camallo-<version>-linux-x86_64.AppImage` from the [latest release](https://github.com/echidistanti/camallo/releases/latest), make it executable (`chmod +x`) and run it. The AppImage carries its update information (GitHub releases, `gh-releases-zsync`), so Gear Lever, AppImageUpdate and similar tools tell you when a newer release is out and download only what changed; the `.zsync` file beside it on the release is what they read.

- **64-bit x86 only**, on a distribution with a glibc at least as new as Ubuntu 22.04's (2.35).
- **WebKitGTK** powers the built-in browser, taken from the system: the package that provides `libwebkit2gtk-4.1` is `webkit2gtk4.1` on Fedora, `libwebkit2gtk-4.1-0` on Ubuntu and Debian and `webkit2gtk-4.1` on Arch. Without it Camallo starts and works, and the browser button says what to install.
- An internet connection on first run: yt-dlp (about 40 MB) and ffmpeg (about 60 MB) are downloaded automatically, as on Windows. The ffmpeg of the system is not used, because some distributions build theirs without the MP3 encoder.
- **Show in folder** asks the file manager over D-Bus to select the file, and opens the folder when none answers.

### macOS

Download `camallo-<version>-macos-arm64.zip` from the [latest release](https://github.com/echidistanti/camallo/releases/latest), unzip it and move `Camallo.app` to *Applications*. Camallo has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security*, scroll to the line about Camallo and press *Open Anyway*. That is needed once for each version. There is no update notice on macOS; download the next release by hand.

- **Apple Silicon only** (M1 and later), macOS 11 or newer.
- An internet connection on first run: yt-dlp (`yt-dlp_macos`, about 35 MB) and ffmpeg with ffprobe (the signed Apple Silicon builds by [Martin Riedl](https://ffmpeg.martin-riedl.de), about 60 MB together, MP3 encoder included) are downloaded automatically and checked against their SHA-256, as on the other systems.
- **The built-in browser is Safari's engine** (WKWebView), in a window of Camallo's own; its cookies and logins are kept apart from Safari's. Apple offers no public way to see a web view's network responses, so Camallo uses WebKit's own resource-load delegate (`_WKResourceLoadDelegate`), which is not public. Camallo checks that it exists before using it: if a future macOS removes it, the browser keeps working with the page script alone, which still finds most videos.
- **Show in folder** selects the file in the Finder.

### macOS, from the Terminal

A file downloaded with `curl` is not marked as coming from the internet, so macOS opens the app without the *Open Anyway* step. Paste this in the Terminal:

```sh
v=0.10.0
curl -fLO "https://github.com/echidistanti/camallo/releases/download/v$v/camallo-$v-macos-arm64.zip"
ditto -x -k "camallo-$v-macos-arm64.zip" /Applications
```

The same three lines with a newer version update it.

## Using it

1. **Add a link.** The address bar at the top has the focus when Camallo opens: paste and press Enter, or **Add**. Only single `http` or `https` addresses are accepted.
2. **Choose.** Each card shows what the video offers. Pick type (video or audio) and quality for that video, or use the bar at the bottom to set them for every video in the list.
3. **Download.** Press **Download** on a card, or the one at the bottom for all of them. Files go to the folder shown in the settings.
4. **Open the result.** A finished card offers **Open** (plays the file) and **Show** (reveals it in Explorer, or in the file manager on Linux).

### When yt-dlp cannot read the address

Many sites hide their video behind a player. In that case the card says so and offers a **Browser** button, and the globe icon in the top bar opens the built-in browser at any time.

1. Open the page in the built-in browser and start the video.
2. When Camallo sees the stream, the **Video detected** panel appears over the page. Press **Download** and the address is sent to the main window, which shows a card for it. The card waits for you like any other: choose and press **Download** there. Nothing a web page does can start a download by itself, not even with *Start at once* on.
3. If several candidates appear, Camallo tries them in order of reliability: a known embedded player first, then the page itself (yt-dlp may know the site), then streaming manifests, then plain files.

What the detector recognises: HLS (`.m3u8`), MPEG-DASH (`.mpd`), Microsoft Smooth Streaming, plain video files (`mp4`, `webm`, `m4v`, `mov`, `mkv`, `flv`, `ogv`), and embedded YouTube, Vimeo, Dailymotion and Streamable players. It ignores stream segments, which are never worth offering one by one, and anything smaller than 64 KiB, which is a tracking clip or an icon.

## Settings

Open them with the gear icon. They are saved between runs.

| Setting | Values | Default |
| --- | --- | --- |
| Container | MP4, MKV, WebM | MP4 |
| Quality | Highest, 1080p, 720p, 480p | Highest |
| Audio only | on / off (saves MP3, best quality) | off |
| Parallel downloads | 1 to 4 | 2 |
| Download folder | any folder | `Videos\Camallo` (`~/Videos/Camallo` on Linux) |
| Sub-folder | optional single folder name inside the download folder, for example one per site or project | empty |
| Start at once | download each video as soon as yt-dlp has read it, without waiting for Download | off |
| Appearance | System, Light, Dark; and the accent: teal, blue, violet, magenta, red, green, graphite | System, violet |

The settings panel also shows, as plain text, the version of yt-dlp in use and how the last look for an update ended; the same line sits at the bottom of the window when nothing is downloading.

MP4 prefers H.264 video with AAC audio, so the files play almost everywhere. MKV keeps whatever the site provides. WebM is re-encoded by ffmpeg when needed.

## How it works

```
                     +---------------------------+
   link  ----------> |  main window (GPUI)       |
                     |  cards, queue, settings   |
                     +--+-----------+----------+-+
                        |           |          ^
          yt-dlp -J     |           | spawns   | JSON lines on stdout
          (info)        v           v          |
                  +-----------+  +------------------------+
                  |  yt-dlp   |  |  browser process       |
                  |  + ffmpeg |  |  (tao + wry; WebView2  |
                  +-----------+  |  or WebKitGTK)         |
                                 |  network + page script |
                                 |  -> Detector           |
                                 +------------------------+
```

<details>
<summary><b>The parts, one by one</b></summary>

- **Main window** (`src/app.rs`, `src/view.rs`, `src/ui.rs`): a [GPUI](https://gpui-kit.com) application, drawn by the graphics card. State is shared with worker threads that read addresses, fetch thumbnails and run downloads.
- **Reading an address** (`src/fetch.rs`, `src/probe.rs`): `yt-dlp -J` for a single video, `--flat-playlist` for a list, then one call per entry for its formats. The result is turned into the height and size options shown on a card.
- **Downloading** (`src/job.rs`): builds the yt-dlp command line. The format selector takes the best picture not taller than the chosen height with the best sound, and falls back to the best available if nothing fits. A job can carry alternative addresses and tries them in order. Stopping a download ends the whole process tree, because yt-dlp starts the real interpreter and ffmpeg: `taskkill /T` on Windows, a process group of its own on Linux.
- **Built-in browser** (`src/browser.rs`, `src/webkit.rs`, `src/bin/camallo-browser.rs`): a process of its own that prints what it finds as JSON lines on stdout, which the main window reads. This keeps a crashing page away from the queue. On Windows it is the same executable, started with `--browser <url>`, running a WebView2 window; on macOS too, running a WKWebView window, whose network responses arrive through WebKit's private resource-load delegate. On Linux it is `camallo-browser`, next to the main program, running a WebKitGTK window: the main program does not link WebKitGTK, so it starts on a system that lacks it and says what to install when the browser is asked for.
- **Detection** (`src/detect.js`, `src/net.rs`, `src/detector.rs`): two sources feed the detector. A script injected in every frame watches `fetch`, `XMLHttpRequest`, the page's resource timings, `<video>` and `<source>` elements, `og:video` metadata and iframes of known players. In parallel, a handler on the WebView2 `WebResourceResponseReceived` event (on Linux, WebKitGTK's `resource-load-started` and the response of each resource) sees every network response with its headers, so streams whose address has no telltale extension are caught by content type. The detector deduplicates and ranks the candidates, names them, and sends up to six, best first, to the main window.
- **Dependencies** (`src/deps.rs`): downloads yt-dlp and ffmpeg (`yt-dlp.exe` and the gyan.dev build on Windows; `yt-dlp_linux` and the GPL build of the newest release branch of FFmpeg-Builds on Linux), verifies SHA-256 checksums, and lets yt-dlp update itself on later starts.
- **WebView2 loader** (`vendor/webview2-com-sys`): on the `windows-gnu` target the upstream crate imports `WebView2Loader.dll`, and without that DLL next to the executable Windows refuses to start the program. The vendored copy looks up the five loader functions at first use and carries the DLL inside the executable, writing it once to a per-user folder. See [`vendor/webview2-com-sys/NOTE.md`](vendor/webview2-com-sys/NOTE.md).

</details>

## Workspace layout

```
src/
  main.rs        entry point; --browser switches to the browser process (Windows)
  bin/camallo-browser.rs  the browser program on Linux, which shares the detector with the main program
  app.rs         application state, worker threads, actions
  view.rs        screens: list, cards, settings, bottom bar
  ui.rs          the controls of the window
  skin.rs        colours, text sizes and controls shared with Pressa, Stiva and RenameBot
  look.rs        light or dark, and the accent colours
  brand.rs       the mark in the title bar
  icons.rs       the icons of the buttons (Lucide)
  fetch.rs       reading an address: one video or a list
  probe.rs       reading what a video offers (formats, sizes)
  job.rs         download jobs and the yt-dlp command line
  deps.rs        first-run download and verification of yt-dlp and ffmpeg
  settings.rs    settings, history, paths
  thumbs.rs      thumbnails for the list
  browser.rs     built-in browser: the WebView2 process on Windows, the WKWebView one on macOS, how the browser is started and what is said when it fails
  webkit.rs      the browser window on Linux (WebKitGTK), run by camallo-browser
  cand.rs        one way to fetch a video, shared by the main program and the browser
  filemanager.rs "Show in folder" on Linux, over D-Bus
  net.rs         which network responses are media
  detector.rs    ranking and naming of detected candidates
  detect.js      script injected into every frame of the browser
tests/           tests for detect.js
vendor/          webview2-com-sys with the loader carried inside the program
installer/       Inno Setup script
packaging/linux/ the AppImage script, the desktop entry and the browser check
packaging/macos/ the script that packs Camallo.app into a zip, and its Info.plist
assets/          the icon: icon.svg is the source, icon.ico goes into the executable, the PNGs into the windows
build.rs         embeds the icon in the Windows executable
.github/         workflows: tests and build, release, installer
```

## Building from source

You need a recent stable Rust (the project uses edition 2024, so Rust 1.85 or newer). On Linux it also needs `pkg-config` and some development files: for the main window `libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev`, for the browser program `libwebkit2gtk-4.1-dev libgtk-3-dev` (names of Debian and Ubuntu).

```sh
cargo test                                   # unit tests
node tests/detect_test.js                    # tests for the injected page script
cargo build --release --target x86_64-pc-windows-gnu
```

Up to 0.6.2 the published executables were cross-compiled from Linux with the `x86_64-pc-windows-gnu` target and `mingw-w64`. From 0.6.3 GitHub builds them on Windows with the MSVC toolchain (see [Releases](#releases)); the cross-compile above still works.

The icon is embedded by `build.rs`, which needs `windres` (the `mingw-w64` package) when cross-compiling. Without it the build still succeeds, with a warning, and the executable has no icon.

Release builds are optimised for size (`opt-level = "s"`, LTO, stripped symbols, `panic = "abort"`), which gives a single executable of roughly 10 MB.

### Tests that use the real tools

Some tests run the real yt-dlp and ffmpeg against a local web server. They are ignored by default:

```sh
export CAMALLO_YTDLP=/path/to/yt-dlp
export CAMALLO_FFDIR=/path/to/ffmpeg/bin
export CAMALLO_BASE=http://127.0.0.1:8765   # serves clip.mp4, hls/master.m3u8 and playlist.html with two <video> elements
cargo test -- --ignored real
```

### Linux

```sh
cargo build --release                        # target/release/camallo and target/release/camallo-browser
packaging/linux/build-appimage.sh 0.10.0      # dist/camallo-0.10.0-linux-x86_64.AppImage
xvfb-run -a packaging/linux/check-browser.sh target/release/camallo-browser
```

The last command is the check GitHub runs: the browser program opens a page with a video, served from this machine, and has to report the page, its title and the video with its size. It needs `python3` and `ffmpeg` (or a video file named by `CAMALLO_CHECK_VIDEO`), and a display, which `xvfb-run` provides.

For interface work, the browser can be replaced by recorded page messages, which are replayed through the detector:

```sh
CAMALLO_FAKE_FEED=messages.jsonl cargo run
```

Each line of the file is one JSON message such as the injected script would send. Press the globe icon: the browser process that starts feeds those messages to the main window, one every second and a half.

### macOS

```sh
cargo build --release                          # target/release/camallo (the browser is the same program)
packaging/macos/build-app.sh 0.10.0             # dist/camallo-0.10.0-macos-arm64.zip, with Camallo.app inside
```

### Releases

Publishing a release on GitHub is all it takes. The workflow in [`.github/workflows/release.yml`](.github/workflows/release.yml) builds `camallo.exe` from the tag, attaches the portable `camallo-<version>-windows-x64.7z`, builds `camallo-<version>-linux-x86_64.AppImage` on Ubuntu 22.04 and attaches that, with its `.zsync` file, too, builds `camallo-<version>-macos-arm64.zip` on an Apple Silicon runner and attaches it, and then calls [`.github/workflows/installer.yml`](.github/workflows/installer.yml), which builds the Windows installer with [Inno Setup](https://jrsoftware.org/isinfo.php) from [`installer/camallo.iss`](installer/camallo.iss) and uploads `camallo-<version>-windows-x64-setup.exe` to the same release. Every push to `main` also runs the tests on all three systems and builds the exe, the AppImage and the Mac app ([`ci.yml`](.github/workflows/ci.yml)), kept for a week as artifacts.

To build the installer by hand, put `camallo.exe` in a folder, then run:

```
ISCC /DMyAppVersion=0.10.0 /DSourceDir=C:\path\to\folder installer\camallo.iss
```

The result lands in `installer\output\`. To rebuild the files of an existing release, run the *Release* workflow (everything) or the *Installer* workflow (only the setup) from the Actions tab and give it the tag.

## Responsible use

Camallo does not break DRM: protected streams are not downloaded.

Camallo is a tool for saving videos you are entitled to save: your own, ones under a licence that allows copies, public-domain material, or copies for personal use where the law of your country allows it. Respect the terms of the sites you use and the rights of the people who made the videos. The authors take no responsibility for how it is used.

## Privacy

Camallo has no telemetry and no account. It talks to the network only to fetch yt-dlp from its GitHub releases, ffmpeg from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/) (Windows), [FFmpeg-Builds](https://github.com/FFmpeg-Builds/FFmpeg-Builds) (Linux) or [Martin Riedl](https://ffmpeg.martin-riedl.de) (macOS), the pages and media you ask for, their thumbnails, and a size check on plain video files it detects.

| What | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Program | `%LOCALAPPDATA%\Programs\Camallo\camallo.exe` (installer) | wherever the AppImage is kept | `Camallo.app`, usually in *Applications* |
| Settings | `%LOCALAPPDATA%\Camallo\settings.json` | `~/.local/share/camallo/settings.json` | `~/Library/Application Support/Camallo/settings.json` |
| History | `%LOCALAPPDATA%\Camallo\history.json` | `~/.local/share/camallo/history.json` | `~/Library/Application Support/Camallo/history.json` |
| yt-dlp and ffmpeg | `%LOCALAPPDATA%\Camallo\bin\` | `~/.local/share/camallo/bin/` | `~/Library/Application Support/Camallo/bin/` |
| WebView2 loader | `%LOCALAPPDATA%\Camallo\runtime\` | not used | not used |
| Built-in browser profile (cookies, logins) | `%LOCALAPPDATA%\Camallo\webview\` (versions up to 0.6.0 kept it in `camallo.exe.WebView2`, next to the executable) | `~/.local/share/camallo/webview/` | WebKit's own store for the app, in `~/Library/WebKit/` |
| Downloaded videos | the folder chosen in the settings | the folder chosen in the settings | the folder chosen in the settings |

## Acknowledgements

Camallo is an independent project, written from scratch, and is not affiliated with yt-dlp or ffmpeg.

| Software | Role | License |
| --- | --- | --- |
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | reads addresses and downloads | Unlicense, downloaded at first run |
| [FFmpeg](https://ffmpeg.org/), builds by [gyan.dev](https://www.gyan.dev/ffmpeg/builds/) (Windows), [FFmpeg-Builds](https://github.com/FFmpeg-Builds/FFmpeg-Builds) (Linux) and [Martin Riedl](https://ffmpeg.martin-riedl.de) (macOS) | merges, remuxes and converts | GPL or LGPL depending on the build; downloaded at first run, not redistributed here |
| [GPUI Kit](https://github.com/longbridge/gpui-kit) with [GPUI](https://www.gpui.rs) | interface | Apache-2.0 |
| [wry](https://github.com/tauri-apps/wry) and [tao](https://github.com/tauri-apps/tao) | built-in browser window | wry: Apache-2.0 or MIT; tao: Apache-2.0 |
| [WebKitGTK](https://webkitgtk.org/) | the browser engine on Linux, taken from the system | LGPL and BSD; not shipped |
| [objc2](https://github.com/madsmtm/objc2) | talks to WebKit on macOS, for the browser's network listener | MIT |
| [winresource](https://github.com/BenjaminRi/winresource) | build-time only: embeds the icon in the executable | MIT |
| [webview2-com-sys](https://github.com/wravery/webview2-rs) | WebView2 bindings, vendored with changes | MIT, see [`vendor/webview2-com-sys/LICENSE`](vendor/webview2-com-sys/LICENSE) |
| `WebView2Loader.dll` | WebView2 loader, from the webview2-com-sys package, signed by Microsoft and carried inside the executable | Microsoft WebView2 SDK terms |

The full list of Rust dependencies is in [`Cargo.lock`](Cargo.lock).

## Author & License

- **Author:** [echidistanti](https://github.com/echidistanti)
- **License:** [MIT](LICENSE)
