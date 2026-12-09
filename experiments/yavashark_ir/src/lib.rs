mod atom;
mod builder;
mod expr;
mod span;
mod statement;
mod swc;
mod thin_slice;

pub use atom::*;
pub use expr::*;
pub use span::*;
pub use statement::*;

pub struct Program<'a> {
    pub kind: ProgramKind,
    pub functions: &'a [&'a Function<'a>],

    pub root: FuncId,
    pub scope_count: u32,
}

pub enum ProgramKind {
    Script,
    Program,
}

pub struct Function<'a> {
    pub name: Ident,
    pub kind: FuncKind,
    pub is_async: bool,
    pub is_generator: bool,
    pub strict: bool,
    pub params: &'a [Pat<'a>],
    pub rest: Option<Pat<'a>>,
    pub body: Body<'a>,
    pub scope: ScopeId,
    pub span: Span,
}

pub enum FuncKind {
    Script,
    Module,
    Normal,
    Arrow,
    Method,
    Getter,
    Setter,
    Constructor,
    DerivedConstructor,
    FieldInit,
    StaticBlock,
}

pub enum Body<'a> {
    Stmts(&'a [Stmt<'a>]),
    Expr(Expr<'a>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ident {
    pub name: Atom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScopeId(pub u32);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FuncId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MethodKind {
    Method,
    Getter,
    Setter,
}
