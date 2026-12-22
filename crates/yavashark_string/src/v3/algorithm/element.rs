



pub trait CodePoint: Sized + Copy{
    fn to_wtf16(self) -> u16;

    #[inline(always)]
    fn cmp<C: CodePoint>(self, other: C) -> std::cmp::Ordering {
        self.to_wtf16().cmp(other.to_wtf16())
    }
}


impl CodePoint for u16 {
    #[inline(always)]
    fn to_wtf16(self) -> u16 {
        self
    }
}

impl CodePoint for u8 {

    #[inline(always)]
    fn to_wtf16(self) -> u16 {
        u16::from(self)
    }
}
