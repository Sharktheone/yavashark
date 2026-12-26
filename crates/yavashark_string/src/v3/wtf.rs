use crate::v3::gc::Gc;
use crate::v3::header::TypeAndLen;
use crate::v3::latin1::Latin1String;
use crate::v3::{StringHeader, Type};
use std::alloc::Layout;
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::NonNull;
use std::{alloc, slice};

#[repr(C)]
#[derive(Debug)]
pub struct Wtf16String {
    header: StringHeader,
    cap: u32,
    write: u32,
    phantom: PhantomData<[u16]>,
}

impl Wtf16String {
    pub fn new(str: &[u16]) -> Option<Gc<Self>> {
        Self::new_with_extra(str, 0)
    }

    pub fn with_capacity(cap: u32) -> Option<Gc<Self>> {
        let layout = Self::layout(cap);

        let ptr = unsafe {
            #[allow(clippy::cast_ptr_alignment)]
            alloc::alloc(layout).cast::<Self>()
        };

        let ptr = NonNull::new(ptr)?;

        unsafe {
            ptr.write(Self {
                header: StringHeader::wtf16(0)?,
                cap,
                write: 0,
                phantom: PhantomData,
            });
        }

        Some(ptr.into())
    }

    pub fn new_with_extra(str: &[u16], extra: u32) -> Option<Gc<Self>> {
        let cap = str
            .len()
            .saturating_add(extra as usize)
            .min(u32::MAX as usize) as u32;

        let slf = Self::with_capacity(cap)?;

        let success = unsafe { Self::write(slf.as_ptr(), str) };

        if !success {
            return None;
        }

        Some(slf)
    }

    pub const fn len(&self) -> u32 {
        self.header.ty_len.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub const fn capacity(&self) -> u32 {
        self.cap
    }
}

impl Wtf16String {
    fn layout(cap: u32) -> Layout {
        let layout = Layout::new::<Self>();

        #[allow(clippy::expect_used)]
        layout
            .extend(Layout::array::<u16>(cap as usize).expect("cannot happen"))
            .expect("cannot happen")
            .0
            .pad_to_align()
    }

    unsafe fn get_data_ptr<'a>(slf: NonNull<Self>) -> &'a mut [u16] {
        unsafe {
            let ptr = slf.offset(1).cast::<u16>();

            slice::from_raw_parts_mut(ptr.as_ptr(), (*slf.as_ptr()).cap as usize)
        }
    }

    unsafe fn get_data_ptr_ref<'a>(slf: NonNull<Self>) -> &'a [u16] {
        unsafe {
            let ptr = slf.offset(1).cast::<u16>();

            slice::from_raw_parts(ptr.as_ptr(), (*slf.as_ptr()).cap as usize)
        }
    }

    unsafe fn write(slf: NonNull<Self>, str: &[u16]) -> bool {
        unsafe {
            let offset = (*slf.as_ptr()).header.ty_len.len() as usize;

            let data = Self::get_data_ptr(slf);

            data[offset..offset + str.len()].copy_from_slice(str);

            let len = offset + str.len();

            if len > TypeAndLen::LEN_MAX as usize {
                return false;
            }

            let len = len as u32;

            (*slf.as_ptr()).header.ty_len.set_len(len);

            (*slf.as_ptr()).write = len;
        }

        true
    }

    unsafe fn drop(slf: NonNull<Self>) {
        unsafe {
            let layout = Self::layout((*slf.as_ptr()).cap);

            alloc::dealloc(slf.cast().as_ptr(), layout);
        }
    }
}

impl Deref for Wtf16String {
    type Target = [u16];
    fn deref(&self) -> &Self::Target {
        unsafe { Self::get_data_ptr_ref(NonNull::from_ref(self)) }
    }
}
