use crate::v3::gc::Gc;
use crate::v3::inner::StringInner;
use crate::v3::{StringHeader, Type, YSString};
use std::ptr::NonNull;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct RopeString {
    header: StringHeader,
    left: StringInner,
    right: StringInner,
}

impl RopeString {
    pub fn new(a: YSString, b: YSString) -> Option<Gc<RopeString>> {
        Some(Gc::new(Self {
            header: StringHeader::rope(a.len() + b.len())?,
            left: a.inner,
            right: b.inner,
        }))
    }

    pub const fn right(&self) -> YSString {
        YSString::from_inner(self.right)
    }

    pub const fn left(&self) -> YSString {
        YSString::from_inner(self.left)
    }
}
