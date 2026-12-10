use crate::v3::gc::Gc;
use crate::v3::{StringHeader, YSString};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SliceString {
    header: StringHeader,
    start: u32,
    len: u32,
    ptr: Gc<StringHeader>,
}
