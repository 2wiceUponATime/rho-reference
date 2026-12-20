# Patterns

```grammar
Pattern ::= "|"? PatternNoTopAlt ("|" PatternNoTopAlt)*;

PatternNoTopAlt ::=
  | PatternWithoutRange
  | RangePatternBound? (".." | "..=") RangePatternBound
  | RangePatternBound "..";

// TODO: structs
PatternWithoutRange ::=
  | LiteralPattern
  | "ref"? "mut"? Ident ("@" PatternNoTopAlt)?
  | "_"
  | ".."
  | TypePath
  | PathInExpr? "(" PatternList? ")"
  | "[" PatternList? "]"
  | MacroInvocation;

PatternList ::= Pattern ("," Pattern)* ","?;

RangePatternBound ::= LiteralPattern | PathExpr;

LiteralPattern ::= "-"? Literal;
```
