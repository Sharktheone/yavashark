use std::fmt::Debug;
use std::ops::Deref;

pub struct ThinSlice<'a, T> {
    pub data: &'a &'a [T], //TODO: this should be an actual thin slice not just a pointer to a slice!
}

impl<T: Debug> Debug for ThinSlice<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.data.fmt(f)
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
        self.data
    }
}