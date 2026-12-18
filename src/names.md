# Names

## Paths

> [!NOTE]
> `crate` is a placeholder until I decide what Rho packages will be called.

### Simple paths

```grammar
SimplePath ::= PathRoot ("::" SimplePathContinuation)?;

SimplePathSegments ::= (Ident "::") Ident;

SimplePathContinuation ::= SimplePathSegments* SimplePathStem;

SimplePathStem ::= Ident | "self";

PathRoot ::= ("::"? Ident) | "crate" | "self" | "super" | "$crate";
```

### Type paths

```grammar
TypePath ::= (TypePathRoot "::")? TypePathSegment ("::" TypePathSegment)*;

TypePathSegment ::= Ident ("::"? GenericArgs)?;

TypePathRoot ::= PathRoot | "Self";
```

### Paths in expressions

```grammar
PathInExpr ::= (TypePathRoot "::")? PathExprSegment ("::" PathExprSegment)*;

PathExprSegment ::= ("::" GenericArgs)?;

QualifiedPathInExpr ::= QualifiedPathType ("::" PathExprSegment)?;

QualifiedPathInType ::= QualifiedPathType ("::" TypePathSegment)?;

QualifiedPathType ::= "[" Type "as" TypePath "]";
```
