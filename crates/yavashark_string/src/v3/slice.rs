use std::ops::Range;
use crate::v3::gc::Gc;
use crate::v3::{StringHeader, Type, YSString};

#[repr(C)]
#[derive(Debug, Clone)]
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

        if let Some(slice) = str.as_slice_str() {
            let new_start = slice.start + range.start;
            let new_len = range.end - range.start;

            return Some(Gc::new(Self {
                header: StringHeader::slice(new_len).expect("TODO: we need to remove this somehow"),
                start: new_start,
                len: new_len,
                ptr: slice.ptr,
            }));
        }
        
        let len = range.end - range.start;

        Some(Gc::new(Self {
            header: StringHeader::slice(len).expect("TODO: we need to remove this somehow"),
            start: range.start,
            len,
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
