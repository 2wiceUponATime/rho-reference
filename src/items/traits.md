# Traits

```grammar
Trait ::= Vis "unsafe"? "trait" Ident GenericParams? \
    (":" Bounds)? WhereClause? TraitBody;

TraitBody ::= "{" InnerAttr* TraitItem* "}";

TraitItem ::=
  | "type" Ident GenericParams? ("=" Type)? WhereClause? ";"
  | FnHeader (";" | BlockExpr)
  | "const" Ident ":" Type ("=" Expr)? ";";
```
