use crate::atom::Atom;
use crate::thin_slice::ThinSlice;
use crate::{Class, FuncId, Ident, MethodKind, Pat, PropKey};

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
    Super(&'a MemberProp<'a>),
    Array(ThinSlice<'a, Option<Arg<'a>>>),
    Assignment(&'a Assign<'a>),
    Await(&'a Self),
    Binary(&'a Binary<'a>),
    Call(&'a Call<'a>),
    Chain(&'a Self), //TODO: in theory we could save a few bytes by using different types since we have optional for all Calls and Members
    Class(&'a Class<'a>),
    Conditional(&'a Cond<'a>),
    Function(FuncId),
    Import(&'a Import<'a>),
    New(&'a Call<'a>),
    Object(ThinSlice<'a, Prop<'a>>),
    Sequence(ThinSlice<'a, Self>),
    This,
    Unary(&'a Unary<'a>),
    Update(&'a Update<'a>),
    Yield(&'a Yield<'a>),
    PrivateIn(&'a PrivateIn<'a>),
    Member(&'a Member<'a>),
}

const _: () = {
    assert!(size_of::<Expr<'static>>() == 16, "Expr must be 16 bytes");
    assert!(size_of::<Expr<'static>>() == size_of::<Option<Expr<'static>>>());
};

#[derive(Debug, Clone, Copy)]
pub struct Regex {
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

#[derive(Debug, Clone, Copy)]
pub struct Arg<'a> {
    pub expr: Expr<'a>,
    pub spread: bool,
}

const _: () = {
    assert!(size_of::<Arg<'static>>() == 24, "Arg must be 16 bytes");
    assert!(
        size_of::<Arg<'static>>() == size_of::<Option<Arg<'static>>>(),
        "Arg must be the same size as Expr"
    );
};

#[derive(Debug, Clone, Copy)]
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

#[derive(Debug, Clone, Copy)]
pub struct Assign<'a> {
    pub op: AssignOp,
    pub target: Pat<'a>,
    pub value: Expr<'a>,
}

#[derive(Debug, Clone, Copy)]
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

#[derive(Debug, Clone, Copy)]
pub struct Binary<'a> {
    pub op: BinaryOp,
    pub left: Expr<'a>,
    pub right: Expr<'a>,
}

#[derive(Debug, Clone, Copy)]
pub struct Call<'a> {
    pub callee: Expr<'a>,
    pub args: &'a [Arg<'a>],
    pub optional: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Cond<'a> {
    pub test: Expr<'a>,
    pub consequent: Expr<'a>,
    pub alternate: Expr<'a>,
}

#[derive(Debug, Clone, Copy)]
pub struct Import<'a> {
    pub source: Expr<'a>,
    pub options: Option<Expr<'a>>,
}

#[derive(Debug, Clone, Copy)]
pub enum Prop<'a> {
    Init {
        key: PropKey<'a>,
        value: Expr<'a>,
    },
    /// `{ a }`, kept apart from `Init` because `{ __proto__ }` does not set the prototype.
    Shorthand(Ident),
    Method {
        key: PropKey<'a>,
        func: FuncId,
        kind: MethodKind,
    },
    Spread(Expr<'a>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Minus,
    Plus,
    Not,
    BitNot,
    TypeOf,
    Void,
    Delete,
}

#[derive(Debug, Clone, Copy)]
pub struct Unary<'a> {
    pub op: UnaryOp,
    pub arg: Expr<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateOp {
    Increment,
    Decrement,
}

#[derive(Debug, Clone, Copy)]
pub struct Update<'a> {
    pub op: UpdateOp,
    pub prefix: bool,
    pub target: Pat<'a>,
}

#[derive(Debug, Clone, Copy)]
pub struct Yield<'a> {
    pub arg: Option<Expr<'a>>,
    pub delegate: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct PrivateIn<'a> {
    pub name: Ident,
    pub right: Expr<'a>,
}

#[derive(Debug, Clone, Copy)]
pub struct Member<'a> {
    pub object: Expr<'a>,
    pub prop: MemberProp<'a>,
    pub optional: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum MemberProp<'a> {
    Name(Atom),
    Private(Ident),
    Computed(Expr<'a>),
}
