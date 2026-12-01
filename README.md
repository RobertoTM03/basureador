<div align="center">

<img src="assets/logo.png" alt="Basureador icon" width="128" height="128">

# Basureador

**Keep it or toss it? Decide in a second.**<br>
Review a folder one item at a time: **keep** or **discard**.

**English** · [Español](README.es.md)

[![Download for Windows](https://img.shields.io/badge/Download-basureador.exe-2a9650?style=for-the-badge&logo=windows)](https://github.com/RobertoTM03/basureador/releases/latest/download/basureador.exe)

Windows 10 and 11 · A single file of about 3.2 MB · No installation · [MIT License](LICENSE)

<img src="docs/img/en/revision.png" alt="Review screen: item list, preview, and the Discard and Keep buttons" width="900">

</div>

## How it works

1. **Pick the folder** you want to review.
2. **Look at each item** in the preview.
3. **Decide** with one key: `→` keep, `←` discard, `Tab` skip.

Made a mistake? `Ctrl+Z` undoes it. Whatever you discard goes to the **Recycle Bin** or to a folder of your choice.

## Main features

### Preview without leaving the app

Images, video, audio, PDF, text and code, 3D models, Word documents (`.docx`) and spreadsheets (`.xlsx`, `.xls`, `.xlsm`, `.ods`).

<table>
  <tr>
    <td width="50%"><img src="docs/img/en/modelo3d.png" alt="3D model preview"></td>
    <td width="50%"><img src="docs/img/en/hoja.png" alt="Spreadsheet preview"></td>
  </tr>
  <tr>
    <td align="center">3D models you can rotate and zoom</td>
    <td align="center">Spreadsheets with their tabs</td>
  </tr>
</table>

### Clear out duplicates in one go

Files are compared **byte by byte**, not just by name. It searches the folder you are viewing and, if you tick **Include subfolders**, the ones inside it too. You choose which copy stays and the rest are discarded at once.

<div align="center">
<img src="docs/img/en/duplicados.png" alt="Duplicate files dialog, showing which copy is kept and which is discarded in each group" width="900">
</div>

### And also

- **Empty folders:** finds them all, and you untick the ones you want to keep.
- **Pick up where you left off:** kept items are marked as processed, or moved to a destination folder.
- **Always up to date:** if the folder changes (a download finishes, for instance), the list refreshes by itself.
- **Your way:** configurable shortcuts, sorting, filters and resizable panels.
- **English and Spanish:** it follows your Windows language, and you can switch at the top right of the setup screen.
- **Stays on your computer:** your files are not uploaded anywhere.

## Download

1. Download [`basureador.exe`](https://github.com/RobertoTM03/basureador/releases/latest/download/basureador.exe) (or see [all releases](https://github.com/RobertoTM03/basureador/releases)).
2. Open it. There is nothing to install.

> [!NOTE]
> The executable is not signed, so Windows SmartScreen may warn you the first time: click **More info → Run anyway**. If you don't trust it, you can [build it yourself](#build-it-yourself).

It needs WebView2, which already ships with Windows 11.

## Build it yourself

This way the `.exe` comes from the code you can inspect in this repository.

1. Install [Rust](https://rustup.rs) (1.85 or later) and the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload, which includes the Windows SDK.
2. Get the code and build it:

   ```sh
   git clone https://github.com/RobertoTM03/basureador
   cd basureador
   cargo build --release --locked
   ```

3. The program is at `target\release\basureador.exe`.

You don't need Node: the JavaScript viewers are already bundled in `assets\`.

## Supported formats

| Type | Extensions | Notes |
|---|---|---|
| Image | `jpg` `jpeg` `jfif` `png` `gif` `webp` `bmp` `svg` `avif` `ico` | |
| Video | `mp4` `m4v` `webm` `mkv` `mov` `ogv` `avi` `wmv` `flv` `mpg` `mpeg` `3gp` | Depends on Windows codecs. If it can't be played, open it in your own player. |
| Audio | `mp3` `wav` `ogg` `flac` `m4a` `aac` `opus` `wma` | Depends on Windows codecs. |
| PDF | `pdf` | |
| 3D model | `glb` `gltf` `obj` `stl` `ply` `fbx` | |
| Document | `docx` | Approximate rendering. |
| Spreadsheet | `xlsx` `xlsm` `xls` `ods` | Values only, up to 1,000 rows and 60 columns. |
| Text and data | `txt` `md` `log` `csv` `tsv` `json` `xml` `yaml` `yml` `toml` `ini` `cfg` `srt` `lrc` | The first 256 KB are shown. |
| Code | `rs` `py` `js` `jsx` `tsx` `html` `htm` `css` `c` `h` `cpp` `hpp` `java` `cs` `go` `sh` `bat` `ps1` `sql` | Shown as text, never executed. |

Any other file can still be reviewed and opened with its default program.

## Keyboard shortcuts

You can change them on the setup screen.

| Key | Action |
|---|---|
| `←` / `Del` | Discard |
| `→` / `Enter` | Keep |
| `Tab` | Skip |
| `Ctrl+Z` | Undo |
| `↑` / `↓` | Move through the list |
| `E` / `Backspace` | Enter the folder / go up |
| `O` | Open with the default program |
| `R` | Show in File Explorer |
| `Ctrl+C` | Copy (image, file or selected text) |
| `Ctrl+Alt+C` / `Ctrl+Alt+P` | Copy the file / the path |
| `Space` | Play or pause |
| `F1` | About |

Right-click the preview to copy, open or show in File Explorer (on 3D models it moves the camera instead). Right-click the list on the left for the empty-folder and duplicate tools.

## Good to know

- Without a destination folder, kept items stay where they are and the mark is saved in `%APPDATA%\basureador`.
- An empty folder can only be discarded.
- Videos with codecs Windows can't play (HEVC without the extension, AVI...) open in your own player.
- Word documents are rendered approximately. Spreadsheets show values, without formulas or formatting.
- `.pptx`, `.ppt` and `.doc` have no preview.
- Windows may permanently delete very large files instead of sending them to the Recycle Bin.
- While you review a folder, Windows won't let you rename or move the folders that contain it. It is released when you go back to **Settings** or close the app.

## For developers

Written in Rust (`tao` + `wry`), with an HTML and JavaScript interface.

To build it, see [Build it yourself](#build-it-yourself). Run the tests with `cargo test`.

- **Icon:** `build.rs` embeds it using `rc.exe` (Windows SDK); without it the build still works, just with no icon. To change it, replace `tools\icon\logo-original.png` and run `python tools\icon\make_icon.py` (requires Pillow).
- **Viewers:** `assets\viewer3d.js` and `assets\docview.js` are committed already bundled. To regenerate them, run `npm ci` and `npm run build` in `tools\viewer3d` or `tools\docview`.
- **Translations:** every interface text lives in `assets\i18n.js`, keyed by the Spanish original. To add a language, add an entry to `LANGS` and a block to `DICT`. Messages produced by Rust (`tr` in `src\main.rs`) only cover Spanish and English; any other language gets them in English.
- **Third-party notices:** after changing dependencies, run `python tools\licenses\generate.py`.
- **Publishing a release:** update `version` in `Cargo.toml` and push a `v*` tag (e.g. `v0.1.0`). GitHub Actions builds and publishes the `.exe`.

## License

[MIT](LICENSE). Third-party components keep their own licenses: [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). The app also shows them in its **About** window.

## Use of artificial intelligence

Generative artificial intelligence was used to develop this project: Claude (Anthropic), through Claude Code, as a coding and writing assistant. It contributed to the code, tests, translations and documentation.
