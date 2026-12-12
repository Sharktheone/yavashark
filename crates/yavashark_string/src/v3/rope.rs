use std::ptr::NonNull;
use crate::v3::gc::Gc;
use crate::v3::{StringHeader, Type, YSString};

#[repr(C)]
#[derive(Debug, Clone)]
pub struct RopeString {
    header: StringHeader,
    left: Gc<StringHeader>,
    right: Gc<StringHeader>,
}

impl RopeString {
    pub fn new(a: YSString, b: YSString) -> Gc<RopeString> {
        Gc::new(Self {
            header: StringHeader::rope(a.len() + b.len()).expect("TODO: We somehow need to remove tis expect ig"),
            left: a.data,
            right: b.data,
        })
    }

    pub const fn right(&self) -> YSString {
        YSString::create(self.right)
    }

    pub const fn left(&self) -> YSString {
        YSString::create(self.left)
    }

    pub const fn len(&self) -> u32 {
        self.left().len() + self.right().len()
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
