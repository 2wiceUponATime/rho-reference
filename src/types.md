# Types

```grammar
/* TODO: const params */

// TODO
Type ::= TypeNoBounds;

// TODO
TypeNoBounds ::= Ident | "!" | "_";

Bounds ::= Bound ("+" Bound)* "+"?;

LifetimeBounds ::= Lifetime ("+" Lifetime)* "+"?;

Bound ::= Lifetime | TraitBound | UseBound;

// TODO: for['a]
TraitBound ::= "?"? TypePath | "(" "?"? TypePath ")";

UseBound ::= "use" "[" (UseBoundArg ",")* UseBoundArg? "]";

UseBoundArg ::= Lifetime | Ident | "Self";
```
