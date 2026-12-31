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

mod algorithm;
mod external;
mod gc;
mod header;
mod inner;
mod latin1;
mod rope;
mod slice;
mod test;
mod wtf;

use crate::v3::external::{ExternalLatin1, ExternalWtf16, Latin1Drop, Wtf16Drop};
use crate::v3::gc::{Gc, Refed};
use crate::v3::header::{StringHeader, Type};
use crate::v3::inner::{
    INLINE_LATIN1_CAP, InnerType, Latin1Str, StringInner, StringRepr, Wtf16Str,
};
use crate::v3::latin1::Latin1String;
use crate::v3::rope::RopeString;
use crate::v3::slice::SliceString;
use crate::v3::wtf::Wtf16String;
use std::alloc;
use std::alloc::Layout;
use std::borrow::Cow;
use std::cmp::PartialEq;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ops::{Deref, Range};
use std::ptr::NonNull;

#[derive(Copy, Clone)]
pub struct YSString {
    inner: StringInner,
}

impl YSString {
    pub const fn new() -> Self {
        Self {
            inner: StringInner::empty(),
        }
    }

    #[must_use]
    pub fn latin1(slice: &[u8]) -> Option<Self> {
        if let Some(inner) = StringInner::latin1(slice) {
            return Some(Self { inner });
        }

        let latin1 = Latin1String::new(slice)?;

        Some(Self::create(latin1.cast()))
    }

    #[must_use]
    pub fn wtf16(slice: &[u16]) -> Option<Self> {
        if let Some(inner) = StringInner::wtf16(slice) {
            return Some(Self { inner });
        }

        let wtf16 = Wtf16String::new(slice)?;

        Some(Self::create(wtf16.cast()))
    }

    #[must_use]
    pub fn ext_latin1(data: *const u8, len: u32, drop: Latin1Drop) -> Option<Self> {
        let ext = ExternalLatin1::new(data, len, drop)?;

        Some(Self::create(ext.cast()))
    }

    #[must_use]
    pub fn ext_wtf16(data: *const u16, len: u32, drop: Wtf16Drop) -> Option<Self> {
        let ext = ExternalWtf16::new(data, len, drop)?;

        Some(Self::create(ext.cast()))
    }

    #[must_use]
    pub fn concat(a: Self, b: Self) -> Option<Self> {
        let rope = RopeString::new(a, b)?;

        Some(Self::create(rope.cast()))
    }

    #[must_use]
    pub fn slice(self, range: Range<u32>) -> Option<Self> {
        if range.is_empty() {
            return Some(Self::new());
        }

        let slice = SliceString::new(self, range)?;

        Some(slice)
    }

    #[must_use]
    pub fn len(self) -> u32 {
        self.header()
            .map_or_else(|| self.len_inline(), |header| header.ty_len.len())
    }

    #[must_use]
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    #[must_use]
    fn header(&'_ self) -> Option<&'_ StringHeader> {
        let ptr = self.inner.as_ptr()?;

        Some(unsafe { ptr.as_ref() })
    }
}

impl YSString {
    fn create(data: Gc<StringHeader>) -> Self {
        Self {
            inner: StringInner::new(data),
        }
    }

    const fn from_inner(inner: StringInner) -> Self {
        Self { inner }
    }
    
    fn as_ptr(&self) -> Option<Refed<StringHeader>> {
        self.inner.as_ptr()
    }

    fn get_ref(&'_ self) -> InnerRef<'_> {
        unsafe {
            match self.inner.as_repr() {
                StringRepr::Ptr(ptr) => {
                    let header = ptr.as_ref();

                    match header.ty_len.ty() {
                        Type::Latin1 => InnerRef::Latin1(ptr.cast()),
                        Type::Wtf16 => InnerRef::Wtf16(ptr.cast()),
                        Type::Slice => InnerRef::Slice(ptr.cast()),
                        Type::Rope => InnerRef::Rope(ptr.cast()),
                        Type::ExternalLatin1 => InnerRef::ExternalLatin1(ptr.cast()),
                        Type::ExternalWtf16 => InnerRef::ExternalWtf16(ptr.cast()),
                    }
                }
                StringRepr::Latin1(latin1) => InnerRef::InlineLatin1(latin1),
                StringRepr::Wtf16(wtf16) => InnerRef::InlineWtf16(wtf16),
            }
        }
    }

    #[must_use]
    fn ty(self) -> Type {
        match self.inner.as_repr() {
            StringRepr::Ptr(ptr) => unsafe { ptr.as_ref().ty() },
            StringRepr::Latin1(_) => Type::Latin1,
            StringRepr::Wtf16(_) => Type::Wtf16,
        }
    }

    /// returns the length assuming it would be stored inline
    const fn len_inline(self) -> u32 {
        let mut bits = self.inner.as_bits();

        bits -= 0x0000_0101_0101_0101;
        bits &= 0xFFFF_8080_8080_8080;

        let zeros = bits.trailing_zeros();

        zeros / 8
    }

    fn is_inline(self) -> bool {
        self.inner.ty() != InnerType::Ptr
    }
}

enum InnerRef<'a> {
    Latin1(Refed<'a, Latin1String>),
    InlineLatin1(Latin1Str),
    InlineWtf16(Wtf16Str),
    Wtf16(Refed<'a, Wtf16String>),
    Slice(Refed<'a, SliceString>),
    Rope(Refed<'a, RopeString>),
    ExternalLatin1(Refed<'a, ExternalLatin1>),
    ExternalWtf16(Refed<'a, ExternalWtf16>),
}


struct SlicedRope<'a> {
    rope: &'a RopeString,
    start: u32,
    len: u32,
}

enum StrRef<'a> {
    Latin1(&'a [u8]),
    Wtf16(&'a [u16]),
    Rope(&'a RopeString),
    Slice(SlicedRope<'a>),
}