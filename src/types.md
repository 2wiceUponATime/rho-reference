# Types

```grammar
/* TODO: const params */

Type ::=
  | TypeNoBounds
  | "impl" Bounds
  | "dyn" Bounds;

// TODO: fn types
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
  | MacroInvocation;

Bounds ::= Bound ("+" Bound)* "+"?;

LifetimeBounds ::= Lifetime ("+" Lifetime)* "+"?;

Bound ::= Lifetime | TraitBound | UseBound;

// TODO: for['a]
TraitBound ::= "?"? TypePath | "(" "?"? TypePath ")";

UseBound ::= "use" "[" (UseBoundArg ",")* UseBoundArg? "]";

UseBoundArg ::= Lifetime | Ident | "Self";
```
