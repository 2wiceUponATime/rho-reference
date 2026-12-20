# Implementations

```grammar
Impl ::= InherentImpl | TraitImpl;

InherentImpl ::= "impl" GenericParams? Type WhereClause? \
    "{" InnerAttr* InherentImplItem* "}";

TraitImpl ::= "unsafe"? "impl" GenericParams? \
    "!"? TypePath "for" Type WhereClause? \
    "{" InnerAttr* TraitImplItem* "}";

InherentImplItem ::=
  | TypeAlias
  | Vis "const" Ident ":" Type "=" Expr ";"
  | FnDecl;

TraitImplItem ::=
  | "type" Ident GenericParams? "=" Type ";"
  | "const" Ident ":" Type "=" Expr ";"
  | FnHeader BlockExpr;
```
