use crate::v3::gc::Gc;
use crate::v3::inner::{StringInner, StringRepr};
use crate::v3::{StringHeader, Type, YSString};
use std::ops::Range;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct SliceString {
    header: StringHeader,
    start: u32,
    ptr: Gc<StringHeader>,
}

impl SliceString {
    pub fn new(str: YSString, range: Range<u32>) -> Option<YSString> {
        let ptr = match str.inner.as_repr() {
            StringRepr::Latin1(latin1) => {
                let r = range.start as usize..range.end as usize;

                let str = latin1.as_ref().get(r)?;

                let inner = StringInner::latin1(str)?;

                return Some(YSString { inner });
            }
            StringRepr::Wtf16(wtf16) => {
                let r = range.start as usize..range.end as usize;

                let str = wtf16.as_ref().get(r)?;

                let inner = StringInner::wtf16(str)?;

                return Some(YSString { inner });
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

            return Some(YSString::create(Gc::new(Self {
                header: StringHeader::slice(new_len)?,
                start: new_start,
                ptr: slice.ptr,
            }).cast()));
        }

        let len = range.end - range.start;

        Some(YSString::create(Gc::new(Self {
            header: StringHeader::slice(len)?,
            start: range.start,
            ptr: ptr.gc(),
        }).cast()))
    }

    pub const fn len(&self) -> u32 {
        self.header.ty_len.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
