# Names

## Paths

> [!NOTE]
> `crate` is a placeholder until I decide what Rho packages will be called.

```grammar
SimplePath ::= PathRoot ("::" SimplePathContinuation)?;

SimplePathSegments ::= (Ident "::") Ident;

SimplePathContinuation ::= SimplePathSegments* SimplePathStem;

SimplePathStem ::= Ident | "self";

TypePath ::= (TypePathRoot "::")? TypePathSegment ("::" TypePathSegment)*;

TypePathSegment ::= Ident ("::"? GenericArgs)?;

PathRoot ::= ("::"? Ident) | "crate" | "self" | "super" | "$crate";

TypePathRoot ::= PathRoot | "Self";
```
