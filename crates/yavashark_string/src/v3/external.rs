use crate::v3::StringHeader;

#[repr(C)]
#[derive(Debug)]
pub struct ExternalLatin1 {
    header: StringHeader,
    data: *const u8,
    drop: Option<unsafe extern "C" fn(*const u8, u32)>,
}

impl ExternalLatin1 {
    pub const fn len(&self) -> u32 {
        self.header.ty_len.len()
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



#[repr(C)]
#[derive(Debug)]
pub struct ExternalWtf16 {
    header: StringHeader,
    data: *const u16,
    drop: Option<unsafe extern "C" fn(*const u16, u32)>,
}

impl ExternalWtf16 {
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

