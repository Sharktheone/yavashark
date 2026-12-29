use crate::v3::external::{ExternalLatin1, ExternalWtf16};
use crate::v3::gc::Refed;
use crate::v3::inner::{Latin1, Latin1Str};
use crate::v3::latin1::Latin1String;
use crate::v3::rope::RopeString;
use crate::v3::slice::SliceString;
use crate::v3::wtf::Wtf16String;
use std::cell::Cell;
use std::fmt::Debug;

#[repr(C)]
#[derive(Clone)]
pub struct StringHeader {
    pub ty_len: TypeAndLen,
    pub hash: Cell<Hash>,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct TypeAndLen(u32); // [3 bits type, 29 bits len]

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Hash(u32);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum Type {
    Latin1 = 0,
    Wtf16 = 1,
    Slice = 2,
    Rope = 3,
    ExternalLatin1 = 4,
    ExternalWtf16 = 5,
}

impl Type {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Latin1),
            1 => Some(Self::Wtf16),
            2 => Some(Self::Slice),
            3 => Some(Self::Rope),
            4 => Some(Self::ExternalLatin1),
            5 => Some(Self::ExternalWtf16),
            _ => None,
        }
    }
}

impl TypeAndLen {
    pub const LEN_MAX: u32 = 0x1FFF_FFFF; // 29 bits
    const LEN_MASK: u32 = 0x1FFF_FFFF; // 29
    const TYPE_OFFSET: u32 = 29; // 3 bits

    const fn new(ty: Type, len: u32) -> Option<Self> {
        if len > Self::LEN_MAX {
            return None;
        }

        let ty_bits = (ty as u32) << Self::TYPE_OFFSET;
        let len_bits = len & Self::LEN_MASK;

        Some(Self(ty_bits | len_bits))
    }

    pub const fn ty(self) -> Type {
        let ty_bits = (self.0 >> Self::TYPE_OFFSET) as u8;

        debug_assert!(Type::from_u8(ty_bits).is_some(), "Invalid type bits");

        unsafe {
            // SAFETY: TypeAndLen can only be contructed by `new`, which ensures that the type bits are valid.
            Type::from_u8(ty_bits).unwrap_unchecked()
        }
    }

    pub const fn len(self) -> u32 {
        self.0 & Self::LEN_MASK
    }

    pub const fn parts(self) -> (Type, u32) {
        (self.ty(), self.len())
    }

    pub const fn set_len(&mut self, len: u32) {
        debug_assert!(len <= Self::LEN_MAX, "Length exceeds maximum allowed value");

        let ty_bits = self.0 & !Self::LEN_MASK; // Clear the length bits
        let len_bits = len & Self::LEN_MASK; // Ensure length fits in 29 bits

        self.0 = ty_bits | len_bits; // Combine type and new length
    }
}

impl StringHeader {
    pub const fn new(ty: Type, len: u32) -> Option<Self> {
        let Some(ty_len) = TypeAndLen::new(ty, len) else {
            return None;
        };

        Some(Self {
            ty_len,
            hash: Cell::new(Hash(0)),
        })
    }

    pub const fn latin1(len: u32) -> Option<Self> {
        Self::new(Type::Latin1, len)
    }

    pub const fn wtf16(len: u32) -> Option<Self> {
        Self::new(Type::Wtf16, len)
    }

    pub const fn slice(len: u32) -> Option<Self> {
        Self::new(Type::Slice, len)
    }

    pub const fn rope(len: u32) -> Option<Self> {
        Self::new(Type::Rope, len)
    }

    pub const fn external_latin1(len: u32) -> Option<Self> {
        Self::new(Type::ExternalLatin1, len)
    }

    pub const fn external_wtf16(len: u32) -> Option<Self> {
        Self::new(Type::ExternalWtf16, len)
    }

    pub const fn ty(&self) -> Type {
        self.ty_len.ty()
    }

    pub const fn len(&self) -> u32 {
        self.ty_len.len()
    }
}

impl Debug for TypeAndLen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (ty, len) = self.parts();

        f.debug_struct("TypeAndLen")
            .field("type", &ty)
            .field("len", &len)
            .finish()
    }
}

impl Debug for Hash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 == 0 {
            write!(f, "Hash(None)")
        } else {
            write!(f, "Hash({:#010x})", self.0)
        }
    }
}

impl Debug for StringHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StringHeader")
            .field("type", &self.ty_len.ty())
            .field("len", &self.ty_len.len())
            .field("hash", &self.hash.get())
            .finish()
    }
}

macro_rules! cast {
    ($name:ident, $ty:ident, $str:ty) => {
        #[inline]
        pub fn $name(self) -> Option<Refed<'a, $str>> {
            //TODO: in theory someone could cast a Refed<'a, u32> to Self but i guess this is out of scope
            let r = unsafe { self.as_ref() };

            if r.ty() != Type::$ty {
                return None;
            }

            Some(self.cast())
        }
    };
}

macro_rules! ucast {
    ($name:ident, $ty:ident, $str:ty) => {
        #[inline]
        pub unsafe fn $name(self) -> Refed<'a, $str> {
            //TODO: in theory someone could cast a Refed<'a, u32> to Self but i guess this is out of scope
            let r = unsafe { self.as_ref() };

            self.cast()
        }
    };
}

impl<'a> Refed<'a, StringHeader> {
    pub fn ty(&self) -> Type {
        let r = unsafe { self.as_ref() };

        r.ty()
    }
    
    
    
    cast!(as_latin1, Latin1, Latin1String);
    cast!(as_wtf16, Wtf16, Wtf16String);
    cast!(as_slice, Slice, SliceString);
    cast!(as_rope, Rope, RopeString);
    cast!(as_ext_latin1, ExternalLatin1, ExternalLatin1);
    cast!(as_ext_wtf16, ExternalWtf16, ExternalWtf16);

    ucast!(as_latin1_unchecked, Latin1, Latin1String);
    ucast!(as_wtf16_unchecked, Wtf16, Wtf16String);
    ucast!(as_slice_unchecked, Slice, SliceString);
    ucast!(as_rope_unchecked, Rope, RopeString);
    ucast!(as_ext_latin1_unchecked, ExternalLatin1, ExternalLatin1);
    ucast!(as_ext_wtf16_unchecked, ExternalWtf16, ExternalWtf16);
}
