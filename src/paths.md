# Paths

> [!NOTE]
> `crate` is a placeholder until I decide what Rho packages will be called.

## Simple paths

```grammar
SimplePath ::= PathRoot ("::" SimplePathContinuation)?;

SimplePathSegments ::= (Ident "::") Ident;

SimplePathContinuation ::= SimplePathSegments* SimplePathStem;

SimplePathStem ::= Ident | "self";

PathRoot ::= ("::"? Ident) | "crate" | "self" | "super" | "$crate";
```

## Type paths

```grammar
TypePath ::= (TypePathRoot "::")? (TypePathSegment "::")* \
  Ident ("::"? (GenericArgs | FnGenericArgs))?;

TypePathSegment ::= Ident ("::"? GenericArgs)?;

TypePathRoot ::= PathRoot | "Self";
```

## Paths in expressions

```grammar
PathInExpr ::= (TypePathRoot "::")? PathExprSegment ("::" PathExprSegment)*;

PathExprSegment ::= Ident ("::" GenericArgs)?;
```

## Qualified paths

```grammar
QualifiedPathInExpr ::= QualifiedPathType ("::" PathExprSegment)+;

QualifiedPathInType ::= QualifiedPathType ("::" TypePathSegment)+;

// In an expression position, the parser has to look ahead for `::` after a
// group to decide if it is a parenthesized expression or qualified path.
QualifiedPathType ::= "(" Type "as" TypePath ")";
```
