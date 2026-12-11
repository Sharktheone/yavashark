use std::ops::Range;
use crate::v3::gc::Gc;
use crate::v3::{StringHeader, Type, YSString};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SliceString {
    header: StringHeader,
    start: u32,
    len: u32,
    ptr: Gc<StringHeader>,
}

impl SliceString {
    fn new(str: YSString, range: Range<u32>) -> Option<Gc<Self>> {
        if str.len() > range.end {
            return None;
        }
        Some(Gc::new(Self {
            header: StringHeader {
                ty: Type::Slice,
            },
            start: range.start,
            len: range.end - range.start,
            ptr: str.data,
        }))
    }
    
    pub const fn len(&self) -> u32 {
        self.len
    }
    
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}
