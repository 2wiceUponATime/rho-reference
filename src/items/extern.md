# External blocks

```grammar
ExternBlock ::= "unsafe" Extern "{" InnerAttr* ExternItem "}";

ExternItem ::= OuterAttr* (MacroInvocationSemi | Vis (FnHeader | ExternStatic) ";");

ExternStatic ::= ItemSafety? "static" "mut"? Ident ":" Type;
```
