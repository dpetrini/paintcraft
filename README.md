# PaintCraft

Want some computing nostalgia, or maybe create simple diagrams, or edit locally an
image as before?

Also good for screen capture minor adjustments or text writing before saving. 

A simple hand-painting program in the classic gray style: pencil, brush, airbrush,
eraser, fill, color picker, magnifier, text, line, curve, rectangle, polygon,
ellipse and rounded rectangle, with selections, copy/paste, undo/redo and
open/save in PNG, BMP, JPEG, GIF and TIFF.

![Screenshot do app](assets/hello_paint.png)

## Download

Ready-made programs are on the **Releases** page of this repository
(Windows `.zip`, Linux `.tar.gz`, macOS `.zip` for Apple Silicon and Intel).

- **Windows:** unzip and run `PaintCraft.exe`.
- **Linux:** `tar xzf PaintCraft-*-linux-x86_64.tar.gz && ./PaintCraft/paintcraft`
- **macOS:** unzip and open `PaintCraft.app`. The app is not notarized, so the first
  time, right-click it and choose **Open**.

## Building from source

```sh
cargo build --release          # program in target/release/
cargo test                     # run the tests
sh scripts/package-macos.sh    # macOS: dist/PaintCraft.app and a zip
```

Linux needs: `libgtk-3-dev libxkbcommon-dev libgl1-mesa-dev`.

## Making a release

GitHub Actions (`.github/workflows/release.yml` at the repository root, building the
project in `app/`) builds all three systems on every
push. To publish a release with the files attached:

```sh
git tag v0.1.0
git push origin v0.1.0
```

License: MIT
