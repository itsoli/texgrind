use std::cmp;

pub const fn align_to<const ALIGNMENT: usize>(n: usize) -> usize {
    n.div_ceil(ALIGNMENT) * ALIGNMENT
}

pub const fn pad_to<const ALIGNMENT: usize>(len: usize) -> usize {
    (ALIGNMENT - len % ALIGNMENT) % ALIGNMENT
}

pub fn prev_power_of_two(x: u32) -> u32 {
    let next = x.next_power_of_two();
    if x == next {
        x
    } else {
        next >> 1
    }
}

pub fn f32_to_unorm8(x: f32) -> u8 {
    (x * u8::MAX as f32) as u8
}

pub fn unorm8_to_f32(x: u8) -> f32 {
    x as f32 / u8::MAX as f32
}

/// Linearly maps value from one range to another (max inclusive).
pub fn map_range(from_val: f32, min_from: f32, max_from: f32, min_to: f32, max_to: f32) -> f32 {
    let from_len = max_from - min_from + 1.0;
    let to_len = max_to - min_to + 1.0;
    let result = ((from_val - min_from) / from_len) * to_len + min_to;
    result.clamp(min_to, max_to)
}

pub fn calc_num_mipmap_levels(width: u32, height: u32, depth: u32) -> u32 {
    u32::BITS - cmp::max(width, cmp::max(height, depth)).leading_zeros()
}

pub struct BlockIterator {
    // width: u32,
    // height: u32,
    stride: u32,
    x_stride: u32,
    x_max: u32,
    y_max: u32,
    block_x: u32,
    block_y: u32,
    block_count_x: u32,
    block_count_y: u32,
    bx: u32,
    by: u32,
    ix: u32,
    iy: u32,
}

impl BlockIterator {
    pub fn new(
        stride: u32,
        width: u32,
        height: u32,
        block_x: u32,
        block_y: u32,
        start: u32,
    ) -> Self {
        let block_count_x = width.div_ceil(block_x);
        let block_count_y = height.div_ceil(block_y);

        Self {
            // width,
            // height,
            stride,
            x_stride: width * stride,
            x_max: (width - 1) * stride,
            y_max: (height - 1) * width * stride,
            block_x,
            block_y,
            block_count_x,
            block_count_y,
            bx: start % block_count_x,
            by: start / block_count_x,
            ix: 0,
            iy: 0,
        }
    }
}

impl Iterator for BlockIterator {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        while self.by < self.block_count_y {
            while self.bx < self.block_count_x {
                while self.iy < self.block_y {
                    if self.ix < self.block_x {
                        let offset_start = cmp::min(
                            self.y_max,
                            (self.by * self.block_x + self.iy) * self.x_stride,
                        );
                        let offset_max = offset_start + self.x_max;
                        let offset = cmp::min(
                            offset_max,
                            offset_start + (self.bx * self.block_x + self.ix) * self.stride,
                        );
                        self.ix += 1;
                        return Some(offset as usize);
                    }
                    self.ix = 0;
                    self.iy += 1;
                }
                self.iy = 0;
                self.bx += 1;
            }
            self.bx = 0;
            self.by += 1;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mipmap_level_count() {
        assert_eq!(calc_num_mipmap_levels(1, 1, 1), 1);
        assert_eq!(calc_num_mipmap_levels(2, 1, 1), 2);
        assert_eq!(calc_num_mipmap_levels(5, 7, 1), 3);
        assert_eq!(calc_num_mipmap_levels(1024, 1024, 1), 11);
        assert_eq!(calc_num_mipmap_levels(16384, 1, 1), 15);
    }
}
