# Use declarations

```grammar
Use ::= Vis "use" (UseTreeRoot | "{" (UseTreeRoot ",")* UseTreeRoot? "}") ";";

UseTreeRoot ::= SimplePath (UseTreeGroup | UseAs)?;

UseTreeGroup ::= "::" ("{" (UseTree ",")* UseTree? "}" | "*");

UseTree ::= SimplePathContinuation (UseTreeGroup | UseAs)? | "*";

UseAs ::= "as" (Ident | "_");
```
