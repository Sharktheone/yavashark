use crate::v3::gc::Gc;
use crate::v3::inner::StringInner;
use crate::v3::{StringHeader, Type, YSString};
use std::ptr::NonNull;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct RopeString {
    header: StringHeader,
    left: Gc<StringHeader>,
    right: Gc<StringHeader>,
}

impl RopeString {
    pub fn new(a: YSString, b: YSString) -> Option<Gc<RopeString>> {

        //TODO: handle inline strings
        let ap = a.as_ptr()?.gc();
        let bp = b.as_ptr()?.gc();

        Some(Gc::new(Self {
            header: StringHeader::rope(a.len() + b.len())?,
            left: ap,
            right: bp,
        }))
    }

    pub fn right(&self) -> YSString {
        YSString::create(self.right)
    }

    pub fn left(&self) -> YSString {
        YSString::create(self.left)
    }
}
