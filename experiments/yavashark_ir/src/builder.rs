#![allow(warnings)]


use bumpalo::Bump;

pub struct Builder<'a> {
    alloc: &'a Bump,

}