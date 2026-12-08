use std::marker::PhantomData;
use std::ptr::NonNull;

pub type Gc<T> = NonNull<T>;

pub struct Refed<'a, T> {
    ptr: NonNull<T>,
    phantom: PhantomData<&'a T>,
}

impl<T> From<NonNull<T>> for Refed<'_, T> {
    fn from(ptr: NonNull<T>) -> Self {
        Refed {
            ptr,
            phantom: PhantomData,
        }
    }
}

impl<'a, T> Refed<'a, T> {
    pub const fn new(ptr: NonNull<T>) -> Self {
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
}

