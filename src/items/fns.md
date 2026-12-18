# Functions

A function declaration.

## Example

```rust
fn main() {
    println!("Hello, World!");
}
```

```grammar
FnDecl ::= FnHeader (BlockExpr | ";");

FnHeader ::= Vis FnQualifiers "fn" Ident GenericParams? "(" FnParams? ")" ("->" Type)? WhereClause?;

FnQualifiers ::= ("const" | "async")? ItemSafety? Extern?;

FnParams ::= (FnParam | SelfParam) ("," FnParam)* ","?;

FnParam ::= Pattern ":" Type;

SelfParam ::= OuterAttr* (ShorthandSelf | TypedSelf);

ShorthandSelf ::= ("&" Lifetime?)? "mut"? "self";

TypedSelf ::= "mut"? "self" ":" Type;
```
