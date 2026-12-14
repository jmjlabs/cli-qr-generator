# cli-qr-generator

A standalone QR code encoder and renderer in Rust supporting configurable Reed-Solomon error correction (`L`, `M`, `Q`, `H`), compact half-block Unicode terminal rendering, and crisp zero-dependency SVG export.

---

## Architecture

```text
  payload + EC level (L/M/Q/H) --> [ encode_qr() ] -> Bit Matrix (W x W modules)
                                         |
                      +------------------+------------------+
                      | Terminal Mode                       | SVG Mode (--svg)
                      v                                     v
           [ render_terminal() ]                  [ render_svg(scale) ]
           Packs 2 vertical rows per char         Emits <svg shape-rendering="crispEdges">
           using Unicode half-blocks              with 4-module quiet zone -> .svg file
           (▀, ▄, █, ' ') -> stdout
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | `ErrorCorrection` enum, QR encoder wrapper, Unicode half-block terminal renderer, and standalone SVG generator. |
| `src/main.rs` | `clap` CLI (`-e`, `--svg`, `--scale`) for terminal display or vector file export. |
| `tests/cli.rs` | Integration tests for terminal rendering and SVG file output. |

---

## Design Decisions & Trade-Offs

- **Half-Block Terminal Packing (`▀`, `▄`, `█`, ` `):** Terminal character cells are roughly twice as tall as they are wide. Packing two vertical matrix rows into one Unicode character produces square, immediately scannable QR codes in half the vertical terminal height.
- **Pure Vector SVG Export (`shape-rendering="crispEdges"`):** Generates lightweight, infinitely scalable SVG files with a standard 4-module quiet zone without pulling in heavy raster image crates.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Render Time | `O(W^2)` | Iterates once over the `W x W` module matrix (`21x21` up to `177x177`). |
| Space Complexity | `O(W^2)` | Output SVG or terminal string buffer. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-qr-generator "https://jinto-josan.github.io"
./target/release/cli-qr-generator "https://github.com/jmjlabs" -e h --svg jmjlabs.svg

make test && make lint
```

---

## Key Engineering Learnings

- **Quiet Zones Are Mandatory for Scanners:** Without a blank border around the finder patterns, phone cameras fail to isolate the QR boundary against dark terminal backgrounds.
- **Half-Block Characters Solve Terminal Aspect Ratio:** Combining pairs of vertical rows (`y` and `y + 1`) corrects the 2:1 monospace aspect ratio cleanly.
