# Statements

```grammar
Stmt ::= Item | Let | ExprWithoutBlock ";" | ExprWithBlock ";"?;

Let ::= OuterAttr* "let" PatternNoTopAlt (":" Type)? ("=" (Expr | LetElseInit))? ";";

LetElseInit ::= (Expr - (Token* "}")) "else" BlockExprNoInnerAttrs;
```
