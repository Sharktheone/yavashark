use std::ops::Range;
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

impl RopeSliceElem {
    pub const fn new(str: YSString, range: Range<u32>) -> Self {
        Self {
            start: range.start,
            len: range.end - range.start,
            ptr: str.data,
        }
    }
}

impl RopeSliceString {
    pub fn new(a: YSString, a_range: Range<u32>, b: YSString, b_range: Range<u32>) -> Gc<Self> {
        Gc::new(Self {
            header: StringHeader {
                ty: crate::v3::Type::RopeSlice,
            },
            left: RopeSliceElem::new(a, a_range),
            right: RopeSliceElem::new(b, b_range),
        })
    }
}