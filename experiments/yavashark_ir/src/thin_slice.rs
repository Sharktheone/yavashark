use std::fmt::Debug;
use std::marker::PhantomData;
use std::ops::Deref;
use std::slice;

#[repr(C, packed(4))]
pub struct ThinSlice<'a, T> {
    len: u32,
    ptr: *const T,
    _phantom: PhantomData<&'a [T]>
}

impl<'a, T> ThinSlice<'a, T> {
    pub(crate) fn new(s: &'a [T]) -> Self {
        let len = s.len();
        let ptr = s.as_ptr();

        #[cfg(debug_assertions)]
        {
            assert!(u32::try_from(len).is_ok(), "ThinSlice length too long!");
        }

        Self {
            len: len as u32,
            ptr,
            _phantom: PhantomData,
        }
    }

}

impl<T: Debug> Debug for ThinSlice<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.deref().fmt(f)
    }
}

impl<T> Copy for ThinSlice<'_, T> {}

impl<T> Clone for ThinSlice<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Deref for ThinSlice<'_, T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        unsafe {
            slice::from_raw_parts(self.ptr, self.len as usize)
        }
    }
}