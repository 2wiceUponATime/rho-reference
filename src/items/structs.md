# Structs

```grammar
StructDecl ::= Vis "struct" Ident GenericParams? (StructFields | TupleStructFields? ";");

StructFields ::= "{" (StructField ",")* StructField? "}";

StructField ::= OuterAttr* Vis Ident ":" Type;

TupleStructFields ::= "(" (TupleStructField ",")* TupleStructField? ")";

TupleStructField ::= OuterAttr* Type;
```
