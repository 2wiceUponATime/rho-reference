# Functions

A function declaration.

## Example

<!-- TODO: syntax highlighting -->

```rho
fn main() {
    println!("Hello, World!");
}

fn print[T: Display](t: T) {
    println!("{t}");
}
```

```grammar
FnDecl ::= Vis FnHeader BlockExpr;

FnHeader ::= FnQualifiers "fn" Ident GenericParams? "(" FnParams? ")" ("->" Type)? WhereClause?;

FnQualifiers ::= ("const" | "async")? ItemSafety? Extern?;

FnParams ::= (FnParam | SelfParam) ("," FnParam)* ","?;

FnParam ::= Pattern ":" Type;

SelfParam ::= OuterAttr* (ShorthandSelf | TypedSelf);

ShorthandSelf ::= ("&" Lifetime?)? "mut"? "self";

TypedSelf ::= "mut"? "self" ":" Type;
```
