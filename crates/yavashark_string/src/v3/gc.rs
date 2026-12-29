use std::fmt::{Debug, Formatter};
use std::marker::PhantomData;
use std::num::NonZeroUsize;
use std::ptr::NonNull;

#[repr(transparent)]
pub struct Gc<T>(NonNull<T>);

impl<T> Debug for Gc<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl<T> Clone for Gc<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Gc<T> {}

impl<T> Gc<T> {
    pub fn new(val: T) -> Self {
        val.into()
    }

    pub const fn from_ptr(ptr: NonNull<T>) -> Self {
        Self(ptr)
    }

    pub const fn cast<U>(self) -> Gc<U> {
        Gc(self.0.cast())
    }

    pub const fn as_ptr(self) -> NonNull<T> {
        self.0
    }
}

impl<T> From<T> for Gc<T> {
    fn from(value: T) -> Self {
        let boxed = Box::new(value);

        Self(Box::into_non_null(boxed))
    }
}

impl<T> From<Box<T>> for Gc<T> {
    fn from(value: Box<T>) -> Self {
        Self(Box::into_non_null(value))
    }
}

// Nice and unsafe!
impl<T> From<NonNull<T>> for Gc<T> {
    fn from(value: NonNull<T>) -> Self {
        Self(value)
    }
}

pub struct Refed<'a, T> {
    ptr: Gc<T>,
    phantom: PhantomData<&'a T>,
}

impl<T> Clone for Refed<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Refed<'_, T> {}

impl<T> From<NonNull<T>> for Refed<'_, T> {
    fn from(ptr: NonNull<T>) -> Self {
        Refed {
            ptr: ptr.into(),
            phantom: PhantomData,
        }
    }
}

impl<'a, T> Refed<'a, T> {
    //TODO(safety): we should take in &'a Gc<T>
    pub const fn new(ptr: Gc<T>) -> Self {
        Refed {
            ptr,
            phantom: PhantomData,
        }
    }

    pub const fn cast<U>(self) -> Refed<'a, U> {
        Refed {
            ptr: self.ptr.cast(),
            phantom: PhantomData,
        }
    }

    pub const unsafe fn as_ref(&self) -> &'a T {
        unsafe { self.ptr.as_ptr().as_ref() }
    }
    
    pub fn gc(&self) -> Gc<T> {
        self.ptr
    }
}
