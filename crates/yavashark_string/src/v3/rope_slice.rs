use crate::v3::gc::Gc;
use crate::v3::{StringHeader, YSString};

#[derive(Debug, Copy, Clone)]
struct RopeSliceElem {
    start: u32,
    len: u32,
    ptr: Gc<StringHeader>,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct RopeSliceString {
    header: StringHeader,
    left: RopeSliceElem,
    right: RopeSliceElem,
}
