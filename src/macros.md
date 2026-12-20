# Macros

```grammar
MacroInvocation ::= SimplePath "!" DelimTokenTree;

MacroInvocationSemi ::= SimplePath (
  | "(" TokenTree* ")" ";"
  | "[" TokenTree* "]" ";"
  | "{" TokenTree* "}");
```
