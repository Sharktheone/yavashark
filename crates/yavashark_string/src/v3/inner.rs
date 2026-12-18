use std::cell::Cell;
use std::hint::unreachable_unchecked;
use std::num::NonZeroUsize;
use std::ptr::NonNull;
use crate::v3::gc::{Gc, Refed};
use crate::v3::header::StringHeader;


pub const INLINE_LATIN1_CAP: usize = 6;
pub const INLINE_WTF16_CAP: usize = 3;

#[derive(Debug, Copy, Clone)]
pub struct StringInner {
    data: u64,
}

pub enum StringRepr<'a> {
    Ptr(Refed<'a, StringHeader>),
    Latin1(Latin1Str),
    Wtf16(Wtf16Str),
}

#[repr(u64)]
#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum InnerType {
    Ptr = 0,
    Latin1 = LATIN1_TAG,
    Wtf16 = WTF16_TAG,
}

pub const LATIN1_TAG: u64 = 0x0001_0000_0000_0000;
pub const WTF16_TAG: u64 = 0x0002_0000_0000_0000;

const LO: u64 = 0x0101_0101_0101_0101;
const HI: u64 = 0x8080_8080_8080_8080;

pub trait Latin1 {
    type Ret;

    fn get(self) -> Self::Ret;
}

impl Latin1 for [u8; 6] {

    type Ret = StringInner;

    fn get(self) -> Self::Ret {

        let mut bits = 0u64;

        let mut i = 0;

        while i < self.len() {
            bits |= u64::from(self[i]) << (i * 8);
            i += 1;
        }

        let data = bits | LATIN1_TAG;

        unsafe {
            StringInner::from_bits(data)
        }
    }
}

impl Latin1 for &[u8] {
    type Ret = Option<StringInner>;


    fn get(self) -> Self::Ret {
        if self.len() > 6 {
            return None;
        }



        //TODO: use three overlapping u16 reads for performance
        let mut bits = 0u64;

        let mut i = 0;

        while i < self.len() {
            bits |= u64::from(self[i]) << (i * 8);
            i += 1;
        }


        let data = bits | LATIN1_TAG;

        unsafe {
            Some(StringInner::from_bits(data))
        }
    }
}

pub trait Wtf16 {
    type Ret;


    fn get(self) -> Self::Ret;
}

impl Wtf16 for [u16; 3] {
    type Ret = StringInner;
    fn get(self) -> Self::Ret {

        let mut bits = 0u64;

        let mut i = 0;

        while i < self.len() {
            bits |= (self[i] as u64) << (i * 16);
            i += 1;
        }

        let data = bits | WTF16_TAG;

        unsafe {
            StringInner::from_bits(data)
        }
    }
}

impl Wtf16 for &[u16] {

    type Ret = Option<StringInner>;

    fn get(self) -> Self::Ret {
        if self.len() > 3 {
            return None;
        }

        //TODO: use three overlapping u16 reads for performance
        let mut bits = 0u64;

        let mut i = 0;

        while i < self.len() {
            bits |= (self[i] as u64) << (i * 16);
            i += 1;
        }

        let data = bits | WTF16_TAG;

        unsafe {
            Some(StringInner::from_bits(data))
        }
    }
}

impl StringInner {
    pub fn new(ptr: Gc<StringHeader>) -> Self {
        Self {
            data: NonNull::expose_provenance(ptr.as_ptr()).get() as u64,
        }
    }

    pub fn latin1<T: Latin1>(data: T) -> T::Ret {
        data.get()
    }

    pub fn wtf16<T: Wtf16>(data: T) -> T::Ret {
        data.get()
    }

    /// SAFETY: The caller must ensure that the bits represent a valid string representation.
    pub const unsafe fn from_bits(bits: u64) -> Self {
        let this = Self {
            data: bits,
        };

        debug_assert!(
            match this.tag() {
                0 if this.data != 0 => true,
                LATIN1_TAG | WTF16_TAG => true,
                _ => false,
            },
            "Invalid string representation bits"
        );

        this
    }

    pub const fn as_bits(self) -> u64 {
        self.data
    }

    pub const fn tag(self) -> u64 {
        self.data & 0xFFFF_0000_0000_0000
    }

    pub const fn ty(self) -> InnerType {
        match self.tag() {
            0 => InnerType::Ptr,
            LATIN1_TAG => InnerType::Latin1,
            WTF16_TAG => InnerType::Wtf16,
            _ => {
                debug_assert!(false, "Invalid string representation tag");

                // SAFETY: This branch cannot be reached since the only code constructing is ourselves and the unsafe from_bits function
                unsafe { unreachable_unchecked() }
            },
        }
    }

    pub const fn is_ptr(self) -> bool {
        self.tag() == 0
    }

    pub const fn is_latin1(self) -> bool {
        self.tag() == LATIN1_TAG
    }

    pub const fn is_wtf16(self) -> bool {
        self.tag() == WTF16_TAG
    }

    pub unsafe fn to_ptr(&self) -> Refed<'_, StringHeader> {
        debug_assert!(self.is_ptr(), "Not a pointer representation");

        unsafe {
            let ns = NonZeroUsize::new_unchecked(self.data as usize);

            let nn = NonNull::with_exposed_provenance(ns);

            Refed::new(nn.into())
        }
    }


    pub fn as_ptr(&self) -> Option<Refed<'_, StringHeader>> {
        if self.is_ptr() {
            Some(unsafe { self.to_ptr() })
        } else {
            None
        }
    }

    pub fn as_repr(&self) -> StringRepr<'_> {
        match self.ty() {
            InnerType::Ptr => {
                let ptr = unsafe { self.to_ptr() };

                StringRepr::Ptr(ptr)
            },
            InnerType::Latin1 => {
                let mut data = [0u8; 6];
                let mut i = 0;
                while i < data.len() {
                    data[i] = ((self.data >> (i * 8)) & 0xFF) as u8;
                    i += 1;
                }
                StringRepr::Latin1(data.into())
            },
            InnerType::Wtf16 => {
                let mut data = [0u16; 3];
                let mut i = 0;
                while i < data.len() {
                    data[i] = ((self.data >> (i * 16)) & 0xFFFF) as u16;
                    i += 1;
                }
                StringRepr::Wtf16(data.into())
            },
        }
    }
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Latin1Str {
    data: [u8; 6],
    _pad: [u8; 2],
}

const _: () = assert!(size_of::<Latin1Str>() == 8);


impl Latin1Str {
    pub const fn new(data: [u8; 6]) -> Self {
        Self {
            data,
            _pad: [0; 2],
        }
    }

    pub fn as_bits(self) -> u64 {
        let mut data = [0u8; 8];

        data[0..6].copy_from_slice(&self.data);

        u64::from_le_bytes(data)
    }

    pub fn as_ref(&self) -> &[u8] {
        &self.data[0..self.len() as usize]
    }

    fn len(self) -> u32 {
        let mut bits = self.as_bits();

        bits -= 0x0000_0101_0101_0101;
        bits &= 0xFFFF_8080_8080_8080;

        let zeros = bits.trailing_zeros();

        zeros / 8


    }
}

impl From<[u8; 6]> for Latin1Str {
    fn from(data: [u8; 6]) -> Self {
        Self::new(data)
    }
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Wtf16Str {
    data: [u16; 3],
    _pad: [u8; 2],
}

impl Wtf16Str {

    pub const fn new(data: [u16; 3]) -> Self {
        Self {
            data,
            _pad: [0; 2],
        }
    }

    pub fn as_bits(self) -> u64 {
        let mut data = [0u8; 8];

        let ptr = unsafe {
            std::slice::from_raw_parts(self.data.as_ptr().cast::<u8>(), 6)
        };

        data[0..6].copy_from_slice(ptr);

        u64::from_le_bytes(data)
    }

    pub fn as_ref(&self) -> &[u16] {
        &self.data[0..self.len() as usize]
    }

    fn len(self) -> u32 {
        let mut bits = self.as_bits();

        bits -= 0x0000_0101_0101_0101;
        bits &= 0xFFFF_8080_8080_8080;

        let zeros = bits.trailing_zeros();

        zeros / 16


    }
}

impl From<[u16; 3]> for Wtf16Str {
    fn from(data: [u16; 3]) -> Self {
        Self::new(data)
    }
}


