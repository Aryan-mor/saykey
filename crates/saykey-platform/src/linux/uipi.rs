//! Linux does not block input into other users' windows on the same display.

pub fn is_above_us(_pid: u32) -> bool {
    false
}
