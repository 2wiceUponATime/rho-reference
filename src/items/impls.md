# Implementations

```grammar
Impl ::= InherentImpl;

InherentImpl ::= "impl" GenericParams? \
        Type WhereClause? AssociatedBody;

TraitImpl ::= "unsafe"? "impl" GenericParams? "!"? \
    TypePath "for" Type WhereClause? AssociatedBody;
```
