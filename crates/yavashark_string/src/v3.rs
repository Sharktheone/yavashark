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

mod latin1;
mod external;
mod gc;
mod rope;
mod rope_slice;
mod slice;
mod wtf;

use crate::v3::latin1::Latin1String;
use crate::v3::external::ExternalString;
use crate::v3::gc::{Gc, Refed};
use crate::v3::rope::RopeString;
use crate::v3::rope_slice::RopeSliceString;
use crate::v3::slice::SliceString;
use crate::v3::wtf::Wtf16String;
use std::alloc;
use std::alloc::Layout;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::ptr::NonNull;

pub struct YSString {
    data: Gc<StringHeader>,
    phantom: PhantomData<StringHeader>,
}

impl YSString {
    const fn get_ref(&'_ self) -> InnerRef<'_> {
        unsafe {
            let ptr = Refed::new(self.data);

            match self.data.as_ref().ty {
                Type::Latin1 => InnerRef::Ascii(ptr.cast()),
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
    Latin1,
    Wtf16,
    Slice,
    Rope,
    RopeSlice,
    External,
}

enum InnerRef<'a> {
    Ascii(Refed<'a, Latin1String>),
    Wtf16(Refed<'a, Wtf16String>),
    Slice(Refed<'a, SliceString>),
    Rope(Refed<'a, RopeString>),
    RopeSlice(Refed<'a, RopeSliceString>),
    External(Refed<'a, ExternalString>),
}
