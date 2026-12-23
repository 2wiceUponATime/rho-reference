# Types

```grammar
Type ::=
  | TypeNoBounds
  | "impl" Bounds
  | "dyn" Bounds;

TypeNoBounds ::=
  | "(" (Type ",")* Type? ")"
  | "impl" TraitBound
  | "dyn" TraitBound
  | TypePath
  | "!"
  | "*" ("mut" | "const") TypeNoBounds
  | "&" Lifetime? "mut"? TypeNoBounds
  | "_"
  | QualifiedPathInType
  | FnType
  | MacroInvocation;

FnType ::= ForLifetimes? "unsafe"? Extern? \
 "fn" "(" FnTypeParams ")" ("->" TypeNoBounds)?;

FnTypeParams ::= (FnTypeParam ",")* (FnTypeParam | "...")?;

FnTypeParam ::= OuterAttr* ((Ident | "_") ":")? Type;
```

## Bounds

```grammar
Bounds ::= Bound ("+" Bound)* "+"?;

LifetimeBounds ::= Lifetime ("+" Lifetime)* "+"?;

Bound ::= Lifetime | TraitBound | UseBound;

TraitBound ::= ("?" | ForLifetimes)? BoundTrait | "(" ("?" ForLifetimes)? BoundTrait ")";

UseBound ::= "use" "[" (UseBoundArg ",")* UseBoundArg? "]";

UseBoundArg ::= Lifetime | Ident | "Self";

ForLifetimes ::= "for" "[" (LifetimeParam ",")* LifetimeParam? "]";

BoundTrait ::= (TypePathRoot "::")? (TypePathSegment "::")* Ident \
  ("::"? "[" (BoundGenericArg ",")* BoundGenericArg? "]")?;

BoundGenericArgs ::= "[" (BoundGenericArg ",")* BoundGenericArg? "]";

BoundGenericArg ::= GenericArg | OuterAttr* TypePathSegment ("=" Type | ":" Bounds);
```
