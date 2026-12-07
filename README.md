# texgrind #

Command-line frontend that compresses PNG images to GPU texture formats (ASTC, BC1–BC7, ETC/ETC2) and writes KTX or KTX2 files.

Each format is handled by a dedicated encoder (see [Used encoders](#used-encoders-)), so one binary and one set of flags covers desktop, mobile and console targets.

- Input: PNG, from a file or stdin
- Output: KTX or KTX2, to a file or stdout
- Mipmap generation, power-of-two and square resizing, vertical flip, sRGB/linear conversion
- Multithreaded

```
texgrind bc7-srgb albedo.png -m -o albedo.ktx2
```

Run `texgrind --help` for all options.

## Formats ##

- ASTC (astcenc)
- BC1 (bc7enc_rdo)
- BC3 (bc7enc_rdo)
- BC4 (bc7enc_rdo)
- BC5 (bc7enc_rdo)
- BC7 (bc7enc_rdo)
- ETC RGB (etcpak)
- ETC2 RGB (etcpak)
- ETC2 RGBA (etcpak)

## Used encoders ##

[etcpak](https://github.com/wolfpld/etcpak)
[Adaptive Scalable Texture Compression (ASTC) Encoder](https://github.com/ARM-software/astc-encoder)
[bc7enc - Fast BC1-7 GPU texture encoders with Rate Distortion Optimization (RDO)](https://github.com/richgel999/bc7enc_rdo)

## Comparison ##

Other CLI tools covering ASTC, BCn and ETC2:

| Tool | ASTC | BCn | ETC2 | Notes |
| --- | --- | --- | --- | --- |
| texgrind | yes | BC1/3/4/5/7 | yes | Open source, one encoder per format |
| [Compressonator](https://github.com/GPUOpen-Tools/compressonator) | yes | BC1–7 | yes | Many input/output formats, GUI, GPU encoding; larger |
| [PVRTexTool](https://developer.imaginationtech.com/pvrtextool/) | yes | BC1–7 | yes | Proprietary; also PVRTC |
| [basisu](https://github.com/BinomialLLC/basis_universal) | via transcode | via transcode | via transcode | Single intermediate format transcoded at load time; not direct encoding |

Not covered by texgrind: BC6H, PVRTC, HDR input, input formats other than PNG.

## Cross compile aarch64-apple-darwin, x86_64-apple-darwin

ISPC must be compiled with architectures x86 and arm enabled. Using Homebrew this can be done by passing `-DX86_ENABLED=ON` and `-DARM_ENABLED=ON` to CMake and recompiling ISPC:

```
brew edit ispc
brew reinstall --build-from-source ispc
```

## Compile x86_64-unknown-linux-gnu via Docker

```
docker run -it --privileged -v $HOME:/src -w /src archlinux:base-devel
pacman -Syu
pacman -S cmake ispc rustup
rustup toolchain install stable-x86_64-unknown-linux-gnu
cargo build --target x86_64-unknown-linux-gnu -r
```
