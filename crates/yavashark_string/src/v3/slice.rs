use std::ops::Range;
use crate::v3::gc::Gc;
use crate::v3::{StringHeader, Type, YSString};
use crate::v3::inner::{StringInner, StringRepr};

#[repr(C)]
#[derive(Debug, Clone)]
pub struct SliceString {
    header: StringHeader,
    start: u32,
    ptr: StringInner,
}

impl SliceString {
    pub fn new(str: YSString, range: Range<u32>) -> Option<Gc<Self>> {
        let ptr = match str.inner.as_repr() {
            StringRepr::Latin1(latin1) => {
                todo!()


            }
            StringRepr::Wtf16(wtf16) => {
                todo!()

            }
            StringRepr::Ptr(refed) => refed,
        };

        let header = unsafe { ptr.as_ref() };


        if header.len() > range.end {
            return None;
        }

        if let Some(slice) = ptr.as_slice() {
            let slice = unsafe { slice.as_ref() };


            let new_start = slice.start + range.start;
            let new_len = range.end - range.start;
        
            return Some(Gc::new(Self {
                header: StringHeader::slice(new_len)?,
                start: new_start,
                ptr: slice.ptr,
            }));
        }
        
        let len = range.end - range.start;

        Some(Gc::new(Self {
            header: StringHeader::slice(len)?,
            start: range.start,
            ptr: str.inner,
        }))
        
    }

    pub const fn len(&self) -> u32 {
        self.header.ty_len.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
