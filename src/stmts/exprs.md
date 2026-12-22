# Expressions

```grammar
BlockExpr ::= "{" InnerAttr* Stmt* ExprWithoutBlock? "}";

BlockExprNoInnerAttrs ::= "{" Stmt* ExprWithoutBlock? "}";

Expr ::= OuterAttr* (ExprWithoutBlock | ExprWithBlock);

ExprWithoutBlock ::=
  | Literal
  | PathExpr
  | "&" ("mut" | "raw" ("const" | "mut"))? Expr
  | DerefExpr
  | ("-" | "!") Expr
  | Expr "?"
  | Expr BinOp Expr
  | RangeExpr
  | Closure
  | Expr "as" TypeNoBounds
  | AssignmentExpr
  | CompoundAssignmentExpr
  | "(" ExprList? ")"
  | "[" ExprList? "]"
  | IndexExpr
  | Expr "." TupleIndex
  | Expr "(" ExprList ")"
  | Expr "." Ident ("::" GenericArgs) "(" ExprList ")"
  | FieldExpr
  | Expr "." "await"
  | PathInExpr "{" StructExprFields "}"
  | "continue" Lifetime?
  | "break" Lifetime? Expr?
  | "return" Expr?
  | "async" "move"? BlockExpr
  | MacroInvocation;

PathExpr ::= PathInExpr | QualifiedPathInExpr;

@ TupleIndex ::= Digit+;

DerefExpr ::= "*" Expr;

IndexExpr ::= Expr "[" Expr "]";

FieldExpr ::= Expr "." (Ident | TupleField);

@ BinOp ::=
  | "+" | "-" | "*" | "/" | "%" | "&" | "|" | "^" | "<<"
  | ">>" |"==" | "!=" | ">" | "<" | ">=" | "<=" | "||" | "&&";

StructExprFields ::= (StructExprField ",")* (StructExprField | ".." Expr)?;

StructExprField ::= (Ident | TupleIndex) ":" Expr;

ExprList ::= Expr ("," Expr)* ","?;

RangeExpr ::= Expr? ".." Expr? | Expr? "..=" Expr;

Closure ::= "fn" "(" ClosureParams? ")" (Expr | "->" Type BlockExpr);

ClosureParams ::= FnParam ("," FnParam) ","?;

ExprWithBlock ::=
  | ("const" | "unsafe") BlockExpr
  | IfExpr
  | LoopExpr
  | "match" Expr BlockExpr;
```

## Assignment

```grammar
Place ::= PathInExpr | DerefExpr | IndexExpr | FieldExpr | "(" Place ")";

AssignTarget ::=
  | Place
  | "_"
  | "(" AssignTargetList ")"
  | "[" AssignTargetList "]"
  | PathInExpr "{" AssignmentDestructuringFields "}";

AssignTargetList ::= (AssignTarget ",")* (".." ("," AssignTarget)* ","?)?;

AssignmentExpr ::= AssignTarget "=" Expr;

AssignmentDestructuringFields ::= (AssignmentDestructuringField ",")* \
  (".." ("," AssignmentDestructuringField)* ","?)?;

AssignmentDestructuringField ::= Ident ":" AssignTarget;

CompoundAssignmentExpr ::= Place CompoundAssignmentOp Expr;

CompoundAssignmentOp ::= ("+" | "-" | "*" | "/" | "%" | "&" | "|" | "^" | "<<" | ">>") "=";
```

## Control flow

Struct literals are not allowed in `if`, `else if`, `while`, `for`, and `match`
headers because the parser cannot determine if the `{` begins the struct body
or the expression body.

```rho
// Syntax error - parsed as `if (Struct) {} ...`
if Struct {}.condition() {}

// Allowed
if (Struct {}).condition() {}
if (Struct {}.condition()) {}
```

In an `if` header, `||` cannot be combined with `let` because it cannot
guarantee that the binding is initialized inside of the body.
```rho
if a || b && let Some(c) = d {
  // If this were allowed and `a` were `true`, `c` would not be assigned to
}
```

```grammar
IfExpr ::= "if" Conditions BlockExprNoInnerAttrs \
  ("else" (BlockExprNoInnerAttrs | IfExpr))?;

Conditions ::= Condition ("&&" Condition)*;

Condition ::= Expr | OuterAttr* "let" Pattern "=" Expr;

MatchExpr ::= "match" Expr "{" InnerAttr* MatchArm* "}";

MatchArm ::= OuterAttr* Pattern ("if" Conditions)? \
  "=>" (ExprWithoutBlock "," | ExprWithBlock ","?);

LoopExpr ::= (Lifetime ":")? LoopHeader? BlockExpr;

LoopHeader ::= "loop" | "while" Expr | "for" Expr "in" Expr;
```

## Precedence

This table lists the order in which operators are grouped from first to last. For example,
`a + b * c == 5 || d > 10` is equivalent to `((a + (b * c)) == 5) || (d > 10)`.

| Position | Operation(s)                                                 | Associativity       |
| -------- | ------------------------------------------------------------ | ------------------- |
| N/A      | Method calls                                                 | N/A                 |
| "        | Field expressions                                            | Left to right       |
| "        | Function calls, indexing                                     | N/A                 |
| Postfix  | `?`                                                          | "                   |
| Prefix   | `-`, `!`, `*`, `&`                                           | "                   |
| Infix    | `as`                                                         | Left to right       |
| "        | `*`, `/`, `%`                                                | "                   |
| "        | `+`, `-`                                                     | "                   |
| "        | `<<`, `>>`                                                   | "                   |
| "        | `&`                                                          | "                   |
| "        | `^`                                                          | "                   |
| "        | `\|`                                                         | "                   |
| "        | `==`, `!=`, `<`, `>`, `<=`, `>=`                             | Require parentheses |
| "        | `&&`                                                         | Left to right       |
| "        | `\|\|`                                                       | "                   |
| N/A      | `..` (prefix, infix, postfix), `..=` (prefix, infix)         | Require parentheses |
| "        | `=`, `+=`, `-=`, `/=`, `%=`, `&=`, `\|=`, `^=`, `<<=`, `>>=` | Right to left       |
| "        | `return`, `break`, closures                                  | N/A                 |
