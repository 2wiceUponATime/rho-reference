# Enumerations

```grammar
Enum ::= Vis "enum" Ident GenericParams? WhereClause? EnumBody;

EnumBody ::= "{" (EnumVariant ",")* EnumVariant? "}";

EnumVariant ::= OuterAttr* Ident (StructFields | TupleFields)? ("=" Expr)?;
```
