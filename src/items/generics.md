# Generic parameters

```grammar
GenericParams ::= "[" (GenericParam ",")* GenericParam? "]";

GenericParam ::= OuterAttr* (LifetimeParam | TypeParam | ConstParam);

LifetimeParam ::= Lifetime (":" LifetimeBounds)?;

TypeParam ::= Ident (":" Bounds?)? ("=" Type)?;

ConstParam ::= "const" Ident ":" Type ("=" GenericArgConst)?;

GenericArgs ::= "[" (GenericArg ",")* GenericArg? "]";

FnGenericArgs ::= "(" (Type ",")* Type? ")" ("->" TypeNoBounds)?;

GenericArg ::=
  | Lifetime
  | Type
  | GenericArgConst;

GenericArgConst ::= BlockExpr | "-"? Literal | Ident;
```

## Where clauses

```grammar
WhereClause ::= "where" (WhereClauseItem ",")* WhereClauseItem?;

WhereClauseItem ::= ForLifetimes? Type ":" Bounds? | Lifetime ":" LifetimeBounds;
```
