# Lexical grammar

## Tokens

```grammar
DelimTokenTree ::= "(" TokenTree* ")" | "{" TokenTree* "}" | "[" TokenTree* "]";

TokenTree ::= DelimTokenTree | Token - ("(" | ")" | "{" | "}" | "[" | "]");

@ Token ::=
    | NonCompoundToken
    | "<="
    | "=="
    | "!="
    | ">="
    | "&&"
    | "||"
    | "<<"
    | ">>"
    | "+="
    | "-="
    | "*="
    | "/="
    | "%="
    | "^="
    | "&="
    | "|="
    | "<<="
    | ">>="
    | ".."
    | "..."
    | "..="
    | "::"
    | "->"
    | "<-"
    | "=>";

@ NonCompoundToken ::=
    |";"
    | ","
    | "."
    | "("
    | ")"
    | "{"
    | "}"
    | "["
    | "]"
    | "@"
    | "#"
    | "~"
    | "?"
    | ":"
    | "$"
    | "="
    | "!"
    | "<"
    | ">"
    | "-"
    | "&"
    | "|"
    | "+"
    | "*"
    | "/"
    | "^"
    | "%"
    | AnyIdent
    | Literal
    | Lifetime;

@ Lifetime ::= "'" AnyIdent;
```

## Literals

```grammar
@ Literal ::= NumLiteral | (("b" | "c")? (StringLiteral | RawStringLiteral));
```

### Numbers

```grammar
@ NumLiteral ::=
    | "0b" BinaryDigit+ AnyNonRawIdent
    | "0o" OctalDigit+ AnyNonRawIdent
    | Digit+ ("." Digit*)? Exponent? AnyNonRawIdent
    | "0x" HexDigit+ AnyNonRawIdent;

@ Exponent ::= "e" ("+" | "-")? Digit+;

@ BinaryDigit ::= "0" | "1";

@ OctalDigit ::= '0'..='7';

@ Digit ::= '0'..='9';

@ HexDigit ::= '0'..='9' | 'a'..='f' | 'A'..='F';
```

### String literals

```grammar
/// A non-raw string literal, not including byte strings and C strings.
@ StringLiteral ::= "\"" (. - ("\\" | "\"") | "\\" StringEscape)* "\"";

/// A raw string literal, including guarded raw strings. The number of hashes on each side must be
/// identical, such as `r"foo"`, `r#"bar"#`, or `r###"baz"###`.
@ RawStringLiteral ::= "r\"" "#"* .*? "\"" "#"*;

@ CharLiteral ::= "b"? "'" (. - "'" | "\\" CharEscape) "'";

/// An escape sequence preceded by a backslash within a char literal.
@ CharEscape ::=
    | "'"
    | "\""
    | "\\"
    | "n"
    | "r"
    | "t"
    | "0"
    | "x" HexDigit HexDigit
    | "u" "{" HexDigit+ "}";

/// An escape sequence preceded by a backslash within a string literal.
@ StringEscape ::= CharEscape | "\n";
```

## Identifiers

```grammar
/// Any identifier not prefixed by `r#`, including keywords and `_`.
@ AnyNonRawIdent ::= (\p{XID_Start} | "_") \p{XID_Continue}*;

/// Any identifier, including keywords and `_`.
@ AnyIdent ::= "r#"? AnyNonRawIdent;

/// Reserved words that are not allowed as variable names, field names, etc.
@ Keyword ::=
    | "as"
    | "async"
    | "await"
    | "break"
    | "const"
    | "continue"
    | "crate"
    | "dyn"
    | "else"
    | "enum"
    | "extern"
    | "false"
    | "fn"
    | "for"
    | "if"
    | "impl"
    | "in"
    | "let"
    | "loop"
    | "match"
    | "mod"
    | "move"
    | "mut"
    | "pub"
    | "ref"
    | "return"
    | "self"
    | "Self"
    | "static"
    | "struct"
    | "super"
    | "trait"
    | "true"
    | "type"
    | "unsafe"
    | "use"
    | "where"
    | "while";

/// An identifier that is not `_` or a [Keyword].
@ Ident ::= AnyIdent - ("_" | Keyword);
```

## Comments

```grammar
@ LineComment ::= "//" !("!" | "/" . - "/") LineCommentTail;

@ LineCommentTail ::= (. - "\n")*;

@ BlockComment ::= "/*" !("!" | "*" . - ("*" | "/")) BlockCommentTail;

@ NestedBlockComment ::= "/*" BlockCommentTail;

@ BlockCommentTail ::= (!"/*" . | NestedBlockComment)*? "*/";
```

### Doc comments

A doc comment is equivalent to a `#[doc = "..."]` attribute.

```grammar
@ OuterDocComment ::= OuterDocLineComment | OuterDocBlockComment;

@ InnerDocComment ::= InnerDocLineComment | InnerDocBlockComment;

@ OuterDocLineComment ::= "///" !"/" LineCommentTail;

@ InnerDocLineComment ::= "//!" LineCommentTail;

@ OuterDocBlockComment ::= "/**" !("*" | "/") BlockCommentTail;

@ InnerDocBlockComment ::= "/*!" BlockCommentTail;
```
