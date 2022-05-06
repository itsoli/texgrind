pub const fn align_to<const ALIGNMENT: usize>(n: usize) -> usize {
    (n + ALIGNMENT - 1) / ALIGNMENT * ALIGNMENT
}

pub fn prev_power_of_two(x: u32) -> u32 {
    let next = x.next_power_of_two();
    if x == next {
        x
    } else {
        next >> 1
    }
}
