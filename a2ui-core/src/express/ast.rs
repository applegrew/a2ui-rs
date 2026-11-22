//! The Express abstract syntax tree.

/// A source span, in byte offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Surface {
        surface_id: String,
        args: Vec<Arg>,
        span: Span,
    },
    DeleteSurface {
        surface_id: String,
        span: Span,
    },
    Assign {
        target: AssignTarget,
        value: Expr,
        span: Span,
    },
    Call {
        call: CallExpr,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignTarget {
    /// `$`-prefixed data-model path, stored without the leading `$`.
    Path(String),
    /// A variable that holds a component, map, event, or check.
    Variable(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    String(String),
    Number(serde_json::Number),
    Bool(bool),
    Null,
    Path(String),
    Variable(String),
    List(Vec<Expr>),
    Map(Vec<(String, Expr)>),
    Call(CallExpr),
    Check(CheckExpr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckExpr {
    pub name: String,
    pub args: Vec<Arg>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallExpr {
    pub name: String,
    pub args: Vec<Arg>,
    pub check: Option<CheckSuffix>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Positional(Expr),
    Named(String, Expr),
    Skipped,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckSuffix {
    pub args: Vec<Arg>,
    pub span: Span,
}
