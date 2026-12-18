# Attributes

```grammar
OuterAttr ::= "#" "[" Attr "]" | OuterDocComment;

InnerAttr ::= "#" "!" "[" Attr "]" | InnerDocComment;

Attr ::= SimplePath AttrInput? | "unsafe" "(" SimplePath AttrInput? ")";

AttrInput ::= DelimTokenTree | "=" Expr;
```
