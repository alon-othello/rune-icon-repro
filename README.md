# rune-icon-repro

A minimal [Rune](https://github.com/anomalyco/rune) app for a Windows rendering bug. In a **transparent** window drawn on Microsoft's software renderer (WARP), anything Rune draws through an isolated layer comes out wrong: a rotated element, or the edge fade of a scroll view. It shows as one solid colour, wrong colours, or nothing. The same window drawn opaque is correct.

- **Rune:** `dev` at `ce34ef8916ee38cd11c694167008bda2d7a45b27`, default features.
- **Last good revision:** `5bcecda`, which drew through wgpu's DX12 backend.
- **Platforms:** Windows, DX12 backend on WARP. macOS with Metal draws correctly.

## What the window shows

One window, 360×340:

| Sample | Code | Goes through a layer |
|---|---|---|
| icon | `icon(&CHEVRON_RIGHT, 24.0)` | no |
| icon 90° | the same icon with `.rotate(FRAC_PI_2)` | yes |
| box | a 28×28 filled `el()` with a child | no |
| box 30° | the same box with `.rotate(0.5)` | yes |
| scroll view | 12 rows in a 200 pt column with `.scroll(..)` and `.scroll_edge_fade(16.0)` | yes (the edge fade) |

Expected, as Metal draws it: [`docs/metal.png`](docs/metal.png).

## Run it

On Windows, from a command prompt:

```
cargo run --release
```

`RUNE_GPU_LOG=1` prints which adapter Rune picks. To force WARP on a machine that has a GPU, also set `WGPU_ADAPTER_NAME=Basic`:

```
set RUNE_GPU_LOG=1
set WGPU_ADAPTER_NAME=Basic
set REPRO_TRANSPARENT=1
target\release\rune-icon-repro.exe
```

The window is an ordinary titled, opaque one. Each of these switches, set to any value, changes one thing:

| Variable | Effect |
|---|---|
| `REPRO_TRANSPARENT` | `WindowOptions::transparent(true)` |
| `REPRO_BORDERLESS` | `WindowOptions::borderless(true)` |
| `REPRO_ON_TOP` | `WindowOptions::always_on_top(true)` |
| `REPRO_NO_BG` | no background fill on the root, so the samples float over what is behind a transparent window |

Headless, one frame to a PNG:

```
target\release\rune-icon-repro.exe --snap out.png --scene default
```

`.cargo/config.toml` links the C runtime statically, so the exe runs on a clean Windows install that has no Visual C++ redistributable. The `windows` workflow builds the exe on every push and uploads it as an artifact.

## What happens on WARP

Run on a Windows 11 VM, on screen, with WARP forced (`WGPU_ADAPTER_NAME=Basic`):

| Window | Runs | Result |
|---|---|---|
| opaque (no switches) | 3 | correct, the same as Metal |
| `REPRO_TRANSPARENT` | 3 | wrong in all 3 |
| `REPRO_TRANSPARENT` and `REPRO_NO_BG` | 1 | wrong |
| `REPRO_TRANSPARENT`, `REPRO_BORDERLESS`, `REPRO_ON_TOP` and `REPRO_NO_BG` | 1 | wrong |

Opaque window, correct: [`docs/windows-opaque.png`](docs/windows-opaque.png).

Transparent window, three runs of the same exe:

![Three runs in a transparent window](docs/windows-transparent.png)

- **icon 90° and box 30°:** each layer's rectangle is one solid colour (opaque white, cyan or magenta), is drawn in wrong colours, or is missing. The unrotated samples next to them are always correct.
- **Scroll view:** the rows under the bottom edge fade (Row 6 and Row 7) are missing, or are solid cyan bars with no text.
- The result changes from run to run.
- A headless `--snap` breaks the same way: wrong colours with WARP forced, and solid white after a fallback to WARP. This was seen with a smaller feature set (`default-features = false`); in our setup the default-features build could not take a headless snap.

Everything outside a layer is correct, text included. That points at the layer composite reading a texture this frame never wrote, or the wrong texture.

Also seen: when Rune falls back to WARP after the adapter below fails, `box 30°` is drawn unrotated, in an opaque window too.

## Also seen on the same VM

The VM's Parallels display adapter is Resource Binding Tier 1. Rune lists it, picks it, and then fails at `CreateRootSignature`, because the root signature always has two 2048-sampler tables and Tier 1 allows fewer. A probe on the same adapter: 16 samplers succeed and 2048 fail with `E_INVALIDARG` (`0x80070057`). Rune then falls back to WARP. wgpu-hal hid Tier 1 adapters, which is why `5bcecda` went straight to WARP.
