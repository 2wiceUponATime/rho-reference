# Expressions

```grammar
// TODO: labels
BlockExpr ::= "{" Stmt* ExprWithoutBlock? "}";

Expr ::= OuterAttr* (ExprWithoutBlock | ExprWithBlock);

// TODO: precedence table and macros
ExprWithoutBlock ::=
    | Literal
    | PathInExpr
    | QualifiedPathInExpr
    | "&" ("mut" | "raw" ("const" | "mut"))? Expr
    | PrefixOp Expr
    | Expr "?"
    | Expr BinOp Expr
    | Expr "as" TypeNoBounds
    | "(" ExprList? ")"
    | "[" ExprList? "]"
    | Expr "[" Expr "]"
    | Expr "." Digit+
    | Expr "(" ExprList ")"
    | Expr "." Ident ("::" GenericArgs) "(" ExprList ")"
    | Expr "." (Ident | "await")
    | "continue" Lifetime?
    | "break" Lifetime? Expr?
    | "return" Expr?
    | "async" "move"? BlockExpr;

PrefixOp ::= "*" | "-" | "!";

@ BinOp ::=
    | ("+" | "-" | "*" | "/" | "%" | "&" | "|" | "^" | "<<" | ">>") "="?
    | "=" | "==" | "!=" | ">" | "<" | ">=" | "<=" | "||" | "&&" | ".." "="?;

ExprList ::= Expr ("," Expr)* ","?;

// TODO: control flow
ExprWithBlock ::= ("const" | "unsafe") BlockExpr | LoopExpr | "match" Expr BlockExpr;
```

## Control flow

Struct literals are not allowed in `if`, `else if`, `while`, `for`, and `match` headers.

```rust
// Syntax error
if Struct {}.condition() {}

// Allowed
if (Struct {}).condition() {}
if (Struct {}.condition()) {}
```

```grammar
LoopExpr ::= (Lifetime ":")? LoopHeader? BlockExpr;

LoopHeader ::= "loop" | "while" Expr | "for" Expr "in" Expr;
```
