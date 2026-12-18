# Structs

```grammar
StructDecl ::= Vis "struct" Ident GenericParams? (StructFields | TupleFields? ";");

StructFields ::= "{" (StructField ",")* StructField? "}";

StructField ::= OuterAttr* Vis Ident ":" Type;

TupleFields ::= "(" (TupleField ",")* TupleField? ")";

TupleField ::= OuterAttr* Type;
```
