# Types

```grammar
/* TODO: const params */

// TODO
Type ::= Ident | "!" | "_";

// TODO
GenericParams ::= "[" (GenericParam ",")* GenericParam? "]";

GenericParam ::= Ident (":" Bounds)? | Lifetime (":" LifetimeBounds)?;

GenericArgs ::= "[" (Type ",")* Type? "]";

// TODO
WhereClause ::= "where" (WhereClauseItem ",")* WhereClauseItem?;

WhereClauseItem ::= Type ":" Bounds? | Lifetime ":" LifetimeBounds;

Bounds ::= Bound ("+" Bound)* "+"?;

LifetimeBounds ::= Lifetime ("+" Lifetime)* "+"?;

Bound ::= Lifetime | TraitBound | UseBound;

// TODO: for['a]
TraitBound ::= "?"? TypePath | "(" "?"? TypePath ")";

UseBound ::= "use" "[" (UseBoundArg ",")* UseBoundArg? "]";

UseBoundArg ::= Lifetime | Ident | "Self";
```
