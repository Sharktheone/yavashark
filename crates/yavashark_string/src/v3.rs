// TODO: string v3 should store the string data inline to the definition
//       this will allow for faster access to the string data and less memory allocations
// There will be one pointer and which has an tag to what the string actually is. That can be
// - InlineAscii
// - InlineWtf16
// - Slice
// - Rope
// - External
// The data will be unsized, since all strings will be now stored inline.

// There should also be an optimization which the interpreter can do when it sees that a string is being mutated while not being shared.

mod gc;
mod ascii;
mod wtf;
mod slice;
mod rope;
mod rope_slice;
mod external;

use std::alloc::Layout;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::ptr::NonNull;
use std::alloc;
use crate::v3::ascii::AsciiString;
use crate::v3::external::ExternalString;
use crate::v3::gc::{Gc, Refed};
use crate::v3::rope::RopeString;
use crate::v3::rope_slice::RopeSliceString;
use crate::v3::slice::SliceString;
use crate::v3::wtf::Wtf16String;

pub struct YSString {
    data: Gc<StringHeader>,
    phantom: PhantomData<StringHeader>,
}

impl YSString {
    //TODO: this should not be usnafe and Ref needs to have a lifetime ig
    const unsafe fn get_ref(&'_ self) -> InnerRef<'_> {
        unsafe {
            let ptr = Refed::new(self.data);

            match self.data.as_ref().ty {
                Type::Ascii => InnerRef::Ascii(ptr.cast()),
                Type::Wtf16 => InnerRef::Wtf16(ptr.cast()),
                Type::Slice => InnerRef::Slice(ptr.cast()),
                Type::Rope => InnerRef::Rope(ptr.cast()),
                Type::RopeSlice => InnerRef::RopeSlice(ptr.cast()),
                Type::External => InnerRef::External(ptr.cast()),
            }
        }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct StringHeader {
    ty: Type,
}

#[derive(Debug, Copy, Clone)]
enum Type {
    Ascii,
    Wtf16,
    Slice,
    Rope,
    RopeSlice,
    External,
}

enum InnerRef<'a> {
    Ascii(Refed<'a, AsciiString>),
    Wtf16(Refed<'a, Wtf16String>),
    Slice(Refed<'a, SliceString>),
    Rope(Refed<'a, RopeString>),
    RopeSlice(Refed<'a, RopeSliceString>),
    External(Refed<'a, ExternalString>),
}



