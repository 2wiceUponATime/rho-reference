# Generic parameters

```grammar
GenericParams ::= "[" (GenericParam ",")* GenericParam? "]";

GenericParam ::= Ident (":" Bounds)? | Lifetime (":" LifetimeBounds)?;

GenericArgs ::= "[" (Type ",")* Type? "]";
```

## Where clauses

```grammar
WhereClause ::= "where" (WhereClauseItem ",")* WhereClauseItem?;

WhereClauseItem ::= Type ":" Bounds? | Lifetime ":" LifetimeBounds;
```
