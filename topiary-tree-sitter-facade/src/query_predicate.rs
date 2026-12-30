use std::borrow::Cow;

pub struct QueryPredicate<'query> {
    pub(crate) inner: &'query tree_sitter::QueryPredicate,
}

impl QueryPredicate<'_> {
    #[inline]
    pub fn operator(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.inner.operator)
    }

    #[inline]
    pub fn args(&self) -> Vec<String> {
        let args: Vec<_> = self
            .inner
            .args
            .iter()
            .map(|s| match s {
                tree_sitter::QueryPredicateArg::String(s) => s.to_string(),
                _ => {
                    unimplemented!("Only string predicate arguments are currently implemented.")
                }
            })
            .collect();

        args
    }
}

impl std::fmt::Debug for QueryPredicate<'_> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, fmt)
    }
}

impl<'query> From<&'query tree_sitter::QueryPredicate> for QueryPredicate<'query> {
    #[inline]
    fn from(inner: &'query tree_sitter::QueryPredicate) -> Self {
        Self { inner }
    }
}

impl std::panic::RefUnwindSafe for QueryPredicate<'_> {}

impl Unpin for QueryPredicate<'_> {}

impl std::panic::UnwindSafe for QueryPredicate<'_> {}
