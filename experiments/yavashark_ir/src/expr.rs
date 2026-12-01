use crate::{FuncId, Pat};
use crate::atom::Atom;
use crate::thin_slice::ThinSlice;

#[derive(Debug, Clone, Copy)]
pub enum Expr<'a> {
    Bool(bool),
    Null,
    Undefined,
    Float(f64),
    Int32(i32),
    String(Atom),
    BigInt(Atom),
    RegExp(&'a Regex),
    Template(&'a Template<'a>),
    TaggedTemplate(&'a TaggedTemplate<'a>),
    Ident(Atom),
    NewTarget,
    ImportMeta,
    Super(&'a SuperProp),
    Array(ThinSlice<'a, Option<Arg<'a>>>),
    Assignment(&'a Assign<'a>),
    Await(&'a Self),
    Binary(&'a Binary<'a>),
    Call(&'a Call<'a>),
    Chain(&'a Chain<'a>),
    Class(&'a Class<'a>),
    Conditional(&'a Conditional<'a>),
    Function(FuncId),
    Import(&'a Import<'a>),
    Logical(&'a Logical<'a>),
    New(&'a New<'a>),
    Object(&'a Object<'a>),
    Sequence(&'a Sequence<'a>),
    This,
    Unary(&'a Unary<'a>),
    Update(&'a Update<'a>),
    Yield(&'a Yield<'a>),
    PrivateIn(&'a PrivateIn<'a>),
    Member(&'a Member<'a>),
    ComputedMember(&'a ComputedMember<'a>),
    PrivateField(&'a PrivateField<'a>),
}

const _: () = {
    assert!(size_of::<Expr<'static>>() == 16, "Expr must be 16 bytes");
    assert!(size_of::<Expr<'static>>() == size_of::<Option<Expr<'static>>>());
};


#[derive(Debug, Clone, Copy)]
struct Regex {
    pub pattern: Atom,
    pub flags: Atom,
}

#[derive(Debug, Clone, Copy)]
pub struct Template<'a> {
    pub quasis: &'a [Atom], // Theoretically a quasi but we don't need the raw ones
    pub exprs: &'a [Expr<'a>],
}

#[derive(Debug, Clone, Copy)]
pub struct TaggedTemplate<'a> {
    pub tag: Expr<'a>,
    pub quasis: &'a [Quasi],
    pub exprs: &'a [Expr<'a>],
}


#[derive(Debug, Clone, Copy)]
pub struct Quasi {
    pub cooked: Option<Atom>,
    pub raw: Atom,
}

pub struct Arg <'a> {
    pub expr: Expr<'a>,
    pub spread: bool,
}
pub enum AssignOp {
    /// `=`
    Assign,
    /// `+=`
    Add,
    /// `-=`
    Sub,
    /// `*=`
    Mul,
    /// `/=`
    Div,
    /// `%=`
    Mod,
    /// `**=`
    Exp,
    /// `<<=`
    LShift,
    /// `>>=`
    RShift,
    /// `>>>=`
    URShift,
    /// `|=`
    BOr,
    /// `^=`
    BXor,
    /// `&=`
    BAnd,
    /// `||=`
    LOr,
    /// `&&=`
    LAnd,
    /// `??=`
    LNull,
}

pub struct Assign<'a> {
    pub op: AssignOp,
    pub target: Pat<'a>,
    pub value: Expr<'a>,
}

pub enum BinaryOp {
    /// `==`
    Eq,
    /// `!=`
    NotEq,
    /// `===`
    StrictEq,
    /// `!==`
    StrictNotEq,
    /// `<`
    Lt,
    /// `<=`
    LtEq,
    /// `>`
    Gt,
    /// `>=`
    GtEq,
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Mod,
    /// `**`
    Exp,
    /// `<<`
    LShift,
    /// `>>`
    RShift,
    /// `>>>`
    URShift,
    /// `|`
    BOr,
    /// `^`
    BXor,
    /// `&`
    BAnd,
    /// `||`
    LOr,
    /// `&&`
    LAnd,
    /// `??`
    LNull,
    /// `in`
    In,
    /// `instanceof`
    InstanceOf,
}

pub struct Binary<'a> {
    pub op: BinaryOp,
    pub left: Expr<'a>,
    pub right: Expr<'a>,
}

