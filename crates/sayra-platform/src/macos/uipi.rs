//! macOS has one permission for all apps instead of levels.

pub fn is_above_us(_pid: u32) -> bool {
    false
}
