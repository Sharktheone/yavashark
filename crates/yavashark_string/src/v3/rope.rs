use crate::v3::{StringHeader, YSString};
use crate::v3::gc::Gc;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct RopeString {
    header: StringHeader,
    left: Gc<YSString>,
    right: Gc<YSString>,
}

