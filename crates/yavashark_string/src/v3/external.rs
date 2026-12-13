use crate::v3::StringHeader;

#[repr(C)]
#[derive(Debug)]
pub struct ExternalString {
    header: StringHeader,
    data: *const u8,
    drop: Option<unsafe extern "C" fn(*const u8, u32)>,
}

impl ExternalString {
    pub const fn len(&self) -> u32 {
        self.header.ty_len.len()
    }
}

impl Drop for ExternalString {
    fn drop(&mut self) {
        if let Some(drop) = self.drop {
            unsafe {
                drop(self.data, self.len());
            }
        }
    }
}
