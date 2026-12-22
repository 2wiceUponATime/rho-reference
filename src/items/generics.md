# Generic parameters

```grammar
/* TODO: split bounds like `Iterator[Item = T]` from types */

GenericParams ::= "[" (GenericParam ",")* GenericParam? "]";

GenericParam ::= OuterAttr* (LifetimeParam | TypeParam | ConstParam);

LifetimeParam ::= Lifetime (":" LifetimeBounds)?;

TypeParam ::= Ident (":" Bounds?)? ("=" Type)?;

ConstParam ::= "const" Ident ":" Type ("=" GenericArgConst)?;

// TODO: Fn(T) -> U
GenericArgs ::= "[" (GenericArg ",")* GenericArg? "]";

GenericArg ::=
  | Lifetime
  | Type
  | GenericArgConst
  | TypePathSegment ("=" Type | ":" Bounds?);

GenericArgConst ::= BlockExpr | "-"? Literal | Ident;
```

## Where clauses

```grammar
WhereClause ::= "where" (WhereClauseItem ",")* WhereClauseItem?;

WhereClauseItem ::= ForLifetimes? Type ":" Bounds? | Lifetime ":" LifetimeBounds;
```
