use crate::v3::YSString;
use crate::v3::algorithm::element::CodePoint;
use std::cmp::Ordering;

pub fn starts_with(str: YSString, prefix: YSString) -> bool {
    false
}

fn ll_starts_with(str: &[u8], prefix: &[u8]) -> bool {
    str.starts_with(prefix)
}

fn ww_starts_with(str: &[u16], prefix: &[u16]) -> bool {
    str.starts_with(prefix)
}

fn lw_starts_with(str: &[u8], prefix: &[u16]) -> bool {
    if str.len() < prefix.len() {
        return false;
    }

    str.iter()
        .copied()
        .zip(prefix.iter().copied())
        .all(|(a, b)| u16::from(a) == b)
}

fn wl_starts_with(str: &[u16], prefix: &[u8]) -> bool {
    if str.len() < prefix.len() {
        return false;
    }

    str.iter()
        .copied()
        .zip(prefix.iter().copied())
        .all(|(a, b)| a == u16::from(b))
}
