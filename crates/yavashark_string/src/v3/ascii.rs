use std::{alloc, slice};
use std::alloc::Layout;
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::NonNull;
use crate::v3::{StringHeader, Type};

#[repr(C)]
#[derive(Debug)]
pub struct AsciiString {
    header: StringHeader,
    cap: u32,
    len: u32,
    phantom: PhantomData<[u8]>,
}

impl AsciiString {
    fn layout(cap: u32) -> Layout {
        let layout = Layout::new::<Self>();

        #[allow(clippy::expect_used)]
        layout
            .extend(Layout::array::<u8>(cap as usize).expect("cannot happen"))
            .expect("cannot happen")
            .0
            .pad_to_align()
    }

    fn with_capacity(cap: u32) -> Option<NonNull<Self>> {
        let layout = Self::layout(cap);

        let ptr = unsafe {
            #[allow(clippy::cast_ptr_alignment)]
            alloc::alloc(layout).cast::<Self>()
        };

        let ptr = NonNull::new(ptr)?;

        unsafe {
            ptr.write(Self {
                header: StringHeader { ty: Type::Ascii },
                cap,
                len: 0,
                phantom: PhantomData,
            });
        }

        Some(ptr)
    }

    fn new_with_extra(str: &str, extra: u32) -> Option<NonNull<Self>> {
        let cap = str
            .len()
            .saturating_add(extra as usize)
            .min(u32::MAX as usize) as u32;

        let slf = Self::with_capacity(cap)?;

        unsafe {
            Self::write(slf, str);
        }

        Some(slf)
    }

    fn new(str: &str) -> Option<NonNull<Self>> {
        Self::new_with_extra(str, 0)
    }

    unsafe fn get_data_ptr<'a>(slf: NonNull<Self>) -> &'a mut [u8] {
        unsafe {
            let ptr = slf.offset(1).cast::<u8>();

            slice::from_raw_parts_mut(ptr.as_ptr(), (*slf.as_ptr()).cap as usize)
        }
    }

    unsafe fn get_data_ptr_ref<'a>(slf: NonNull<Self>) -> &'a [u8] {
        unsafe {
            let ptr = slf.offset(1).cast::<u8>();

            slice::from_raw_parts(ptr.as_ptr(), (*slf.as_ptr()).cap as usize)
        }
    }

    unsafe fn write(slf: NonNull<Self>, str: &str) {
        unsafe {
            let offset = (*slf.as_ptr()).len as usize;

            let data = Self::get_data_ptr(slf);

            data[offset..offset + str.len()].copy_from_slice(str.as_bytes());
        }
    }

    unsafe fn drop(slf: NonNull<Self>) {
        unsafe {
            let layout = Self::layout((*slf.as_ptr()).cap);

            alloc::dealloc(slf.cast().as_ptr(), layout);
        }
    }
}

impl Deref for AsciiString {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        unsafe {
            let slice = Self::get_data_ptr_ref(NonNull::from_ref(self));

            str::from_utf8_unchecked(slice)
        }
    }
}

