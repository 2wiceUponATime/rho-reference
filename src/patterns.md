# Patterns

```grammar
Pattern ::= "|"? PatternNoTopAlt ("|" PatternNoTopAlt)*;

PatternNoTopAlt ::=
  | PatternWithoutRange
  | RangePatternBound? (".." | "..=") RangePatternBound
  | RangePatternBound "..";

PatternWithoutRange ::=
  | LiteralPattern
  | "ref"? "mut"? Ident ("@" PatternNoTopAlt)?
  | "_"
  | ".."
  | TypePath
  | PathInExpr? "(" PatternList? ")"
  | PathInExpr "{" StructPatternFields "}"
  | "[" PatternList? "]"
  | MacroInvocation;

StructPatternFields ::= (StructPatternField ",")* (StructPatternField | "..")?;

StructPatternField ::= (Ident | TupleIndex) ":" Pattern;

PatternList ::= Pattern ("," Pattern)* ","?;

RangePatternBound ::= LiteralPattern | PathExpr;

LiteralPattern ::= "-"? Literal;
```
