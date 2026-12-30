pub struct QueryCursor {
    pub(crate) inner: tree_sitter::QueryCursor,
}

impl QueryCursor {
    #[inline]
    pub fn new() -> Self {
        let inner = tree_sitter::QueryCursor::new();
        Self { inner }
    }
}

impl Default for QueryCursor {
    fn default() -> Self {
        Self::new()
    }
}

impl From<tree_sitter::QueryCursor> for QueryCursor {
    #[inline]
    fn from(inner: tree_sitter::QueryCursor) -> Self {
        Self { inner }
    }
}

impl std::panic::RefUnwindSafe for QueryCursor {}

impl Unpin for QueryCursor {}

impl std::panic::UnwindSafe for QueryCursor {}
