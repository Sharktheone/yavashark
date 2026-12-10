use crate::v3::gc::Gc;
use crate::v3::{StringHeader, YSString};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct RopeString {
    header: StringHeader,
    left: Gc<StringHeader>,
    right: Gc<StringHeader>,
}
