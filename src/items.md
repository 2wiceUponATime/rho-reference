# Items

```grammar
SourceFile ::= InnerAttr* Item*;

// TODO: macro declarations
Item ::= OuterAttr* (
  | Mod
  | Use
  | FnDecl
  | TypeAlias
  | StructDecl
  | Enum
  | ConstDecl
  | StaticDecl
  | Trait
  | Impl
  | MacroInvocationSemi);

Extern ::= "extern" (StringLiteral | RawStringLiteral);

Vis ::= ("pub" ("(" ("crate" | "self" | "super" | VisIn) ")")?)?;

VisIn ::= "in" ("crate" | "self" | "super") ("::" SimplePathContinuation)?;

ItemSafety ::= "unsafe" | "safe";
```
