use crate::v3::StringHeader;
use crate::v3::gc::Gc;
use std::ops::Deref;

pub type Latin1Drop = Option<unsafe extern "C" fn(*const u8, u32)>;

#[repr(C)]
#[derive(Debug)]
pub struct ExternalLatin1 {
    header: StringHeader,
    data: *const u8,
    drop: Latin1Drop,
}

impl ExternalLatin1 {
    pub fn new(data: *const u8, len: u32, drop: Latin1Drop) -> Option<Gc<Self>> {
        let this = Self {
            header: StringHeader::external_latin1(len)?,
            data,
            drop,
        };

        Some(Gc::new(this))
    }

    pub const fn len(&self) -> u32 {
        self.header.ty_len.len()
    }
}

impl Deref for ExternalLatin1 {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        unsafe { std::slice::from_raw_parts(self.data, self.len() as usize) }
    }
}

impl Drop for ExternalLatin1 {
    fn drop(&mut self) {
        if let Some(drop) = self.drop {
            unsafe {
                drop(self.data, self.len());
            }
        }
    }
}

pub type Wtf16Drop = Option<unsafe extern "C" fn(*const u16, u32)>;

#[repr(C)]
#[derive(Debug)]
pub struct ExternalWtf16 {
    header: StringHeader,
    data: *const u16,
    drop: Wtf16Drop,
}

impl ExternalWtf16 {
    pub fn new(data: *const u16, len: u32, drop: Wtf16Drop) -> Option<Gc<Self>> {
        let this = Self {
            header: StringHeader::external_wtf16(len)?,
            data,
            drop,
        };

        Some(Gc::new(this))
    }

    pub const fn len(&self) -> u32 {
        self.header.ty_len.len()
    }
}

impl Drop for ExternalWtf16 {
    fn drop(&mut self) {
        if let Some(drop) = self.drop {
            unsafe {
                drop(self.data, self.len());
            }
        }
    }
}

impl Deref for ExternalWtf16 {
    type Target = [u16];

    fn deref(&self) -> &Self::Target {
        unsafe { std::slice::from_raw_parts(self.data, self.len() as usize) }
    }
}
