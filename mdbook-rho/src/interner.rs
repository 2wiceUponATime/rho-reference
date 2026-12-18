use indexmap::IndexSet;
use nonmax::NonMaxU32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Symbol(NonMaxU32);

impl Symbol {
    #[inline]
    pub const fn new(index: u32) -> Self {
        Self(NonMaxU32::new(index).expect("symbol index overflow"))
    }

    #[inline]
    pub const fn index(self) -> u32 {
        self.0.get()
    }
}

#[derive(Default)]
pub struct Interner {
    set: IndexSet<Box<str>>,
}

impl Interner {
    #[inline]
    pub fn intern(&mut self, s: &str) -> Symbol {
        if let Some(i) = self.set.get_index_of(s) {
            return Symbol::new(i as u32);
        }
        let (i, _) = self.set.insert_full(s.into());
        Symbol::new(i as u32)
    }

    #[inline]
    pub fn try_get(&self, s: Symbol) -> Option<&str> {
        self.set.get_index(s.index() as usize).map(|v| &**v)
    }

    #[inline]
    pub fn get(&self, s: Symbol) -> &str {
        self.try_get(s).expect("missing symbol")
    }
}
