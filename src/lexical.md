# Lexical grammar

## Tokens

A token tree is a list of tokens with balanced delimiters.

```grammar
DelimTokenTree ::= "(" TokenTree* ")" | "{" TokenTree* "}" | "[" TokenTree* "]";

TokenTree ::= DelimTokenTree | Token - ("(" | ")" | "{" | "}" | "[" | "]");

Token ::=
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

NonCompoundToken ::=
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
```

## Literals

```grammar
@ Literal ::= NumLiteral | (("b" | "c")? (StringLiteral | RawStringLiteral)) | "true" | "false";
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
@ StringLiteral ::= "\"" (. - ("\\" | "\"") | "\\" StringEscape)* "\"";

@ RawStringLiteral ::= "r\"" "#"* .*? "\"" "#"*;

@ CharLiteral ::= "b"? "'" (. - "'" | "\\" CharEscape) "'";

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

@ StringEscape ::= CharEscape | "\n";
```

## Identifiers

```grammar
@ AnyNonRawIdent ::= (\p{XID_Start} | "_") \p{XID_Continue}*;

@ AnyIdent ::= "r#"? AnyNonRawIdent;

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

@ Ident ::= AnyIdent - ("_" | Keyword);

@ Lifetime ::= "'" AnyIdent;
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
