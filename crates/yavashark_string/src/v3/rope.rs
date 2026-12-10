use std::ptr::NonNull;
use crate::v3::gc::Gc;
use crate::v3::{StringHeader, Type, YSString};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct RopeString {
    header: StringHeader,
    left: Gc<StringHeader>,
    right: Gc<StringHeader>,
}

impl RopeString {
    pub fn new(a: YSString, b: YSString) -> Gc<RopeString> {
        Gc::new(Self {
            header: StringHeader {
                ty: Type::Rope,
            },
            left: a.data,
            right: b.data,
        })
    }
}
