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
#[derive(Debug, Clone)]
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

    pub const fn len(&self) -> u32 {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl RopeSliceString {
    pub fn new(a: YSString, a_range: Range<u32>, b: YSString, b_range: Range<u32>) -> Gc<Self> {
        let len = a_range.end - a_range.start + b_range.end - b_range.start;
        
        Gc::new(Self {
            header: StringHeader::rope_slice(len).expect("TODO; we need to remove this somehow"),
            left: RopeSliceElem::new(a, a_range),
            right: RopeSliceElem::new(b, b_range),
        })
    }

    pub const fn len(&self) -> u32 {
        self.left.len() + self.right.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}