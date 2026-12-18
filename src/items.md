# Items

```grammar
SourceFile ::= InnerAttr* Item*;

Item ::= OuterAttr* (Use | Mod | FnDecl | StructDecl | Impl);

Extern ::= "extern" (StringLiteral | RawStringLiteral);

Vis ::= ("pub" ("(" ("crate" | "self" | "super" | VisIn) ")")?)?;

VisIn ::= "in" ("crate" | "self" | "super") ("::" SimplePathContinuation)?;

ItemSafety ::= "unsafe" | "safe";
```
