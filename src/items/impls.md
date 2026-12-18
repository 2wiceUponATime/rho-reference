# Implementations

```grammar
Impl ::= InherentImpl;

InherentImpl ::= "impl" GenericParams? ImplTail;

TraitImpl ::= "unsafe"? "impl" GenericParams? "!"? TypePath "for" ImplTail;

ImplTail ::= Type WhereClause? AssociatedBody;
```
