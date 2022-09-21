# texgrind #

Texture compression tool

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
