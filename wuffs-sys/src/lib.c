// Enable PNG module and it's dependencies.
#define WUFFS_CONFIG__MODULES
#define WUFFS_CONFIG__MODULE__ADLER32
#define WUFFS_CONFIG__MODULE__BASE
#define WUFFS_CONFIG__MODULE__CRC32
#define WUFFS_CONFIG__MODULE__DEFLATE
#define WUFFS_CONFIG__MODULE__PNG
#define WUFFS_CONFIG__MODULE__ZLIB

#include "../vendor/release/c/wuffs-v0.4.c"

// wrappers for static inline functions

wuffs_base__slice_u8
wuffs_base__make_slice_u8_(uint8_t* ptr, size_t len);

wuffs_base__io_buffer
wuffs_base__ptr_u8__reader_(uint8_t* ptr, size_t len, bool closed);

wuffs_base__pixel_alpha_transparency
wuffs_base__pixel_format__transparency_(const wuffs_base__pixel_format* f);

void
wuffs_base__pixel_config__set_(wuffs_base__pixel_config* c,
                               uint32_t pixfmt_repr,
                               uint32_t pixsub_repr,
                               uint32_t width,
                               uint32_t height);

wuffs_base__pixel_format
wuffs_base__pixel_config__pixel_format_(const wuffs_base__pixel_config* c);

wuffs_base__pixel_subsampling
wuffs_base__pixel_config__pixel_subsampling_(const wuffs_base__pixel_config* c);

uint32_t
wuffs_base__pixel_config__width_(const wuffs_base__pixel_config* c);

uint32_t
wuffs_base__pixel_config__height_(const wuffs_base__pixel_config* c);

wuffs_base__status
wuffs_base__pixel_buffer__set_from_slice_(wuffs_base__pixel_buffer* pb,
                                          const wuffs_base__pixel_config* pixcfg,
                                          wuffs_base__slice_u8 pixbuf_memory);

#undef WUFFS_BASE__PIXEL_BLEND__SRC
#undef WUFFS_BASE__PIXEL_BLEND__SRC_OVER
#define WUFFS_BASE__PIXEL_BLEND__SRC 0
#define WUFFS_BASE__PIXEL_BLEND__SRC_OVER 1

#if defined(WUFFS_IMPLEMENTATION)

wuffs_base__slice_u8
wuffs_base__make_slice_u8_(uint8_t* ptr, size_t len) {
    return wuffs_base__make_slice_u8(ptr, len);
}

wuffs_base__io_buffer
wuffs_base__ptr_u8__reader_(uint8_t* ptr, size_t len, bool closed) {
    return wuffs_base__ptr_u8__reader(ptr, len, closed);
}

wuffs_base__pixel_alpha_transparency
wuffs_base__pixel_format__transparency_(const wuffs_base__pixel_format* f) {
    return wuffs_base__pixel_format__transparency(f);
}

void
wuffs_base__pixel_config__set_(wuffs_base__pixel_config* c,
                               uint32_t pixfmt_repr,
                               uint32_t pixsub_repr,
                               uint32_t width,
                               uint32_t height) {
    wuffs_base__pixel_config__set(c, pixfmt_repr, pixsub_repr, width, height);
}

wuffs_base__pixel_format
wuffs_base__pixel_config__pixel_format_(const wuffs_base__pixel_config* c) {
    return wuffs_base__pixel_config__pixel_format(c);
}

wuffs_base__pixel_subsampling
wuffs_base__pixel_config__pixel_subsampling_(const wuffs_base__pixel_config* c) {
    return wuffs_base__pixel_config__pixel_subsampling(c);
}

uint32_t
wuffs_base__pixel_config__width_(const wuffs_base__pixel_config* c) {
    return wuffs_base__pixel_config__width(c);
}

uint32_t
wuffs_base__pixel_config__height_(const wuffs_base__pixel_config* c) {
    return wuffs_base__pixel_config__height(c);
}

wuffs_base__status
wuffs_base__pixel_buffer__set_from_slice_(wuffs_base__pixel_buffer* pb,
                                          const wuffs_base__pixel_config* pixcfg,
                                          wuffs_base__slice_u8 pixbuf_memory) {
    return wuffs_base__pixel_buffer__set_from_slice(pb, pixcfg, pixbuf_memory);
}

#endif // defined(WUFFS_IMPLEMENTATION)
