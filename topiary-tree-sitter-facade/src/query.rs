use crate::{
    error::QueryError, language::Language, node::Node, query_cursor::QueryCursor,
    query_predicate::QueryPredicate,
};
use streaming_iterator::StreamingIterator;

pub struct Query {
    pub(crate) inner: tree_sitter::Query,
}

impl Query {
    #[inline]
    pub fn new(language: &Language, source: &str) -> Result<Self, QueryError> {
        let inner = tree_sitter::Query::new(&language.inner, source)
            .map_err(|e| QueryError::new(source, e))?;
        Ok(Self { inner })
    }

    #[inline]
    pub fn matches<
        'query,
        'cursor: 'query,
        'tree: 'query,
        T: tree_sitter::TextProvider<I> + 'query,
        I: AsRef<[u8]> + 'query,
    >(
        &'query self,
        node: &Node<'tree>,
        source: T,
        cursor: &'cursor mut QueryCursor,
    ) -> impl StreamingIterator<Item = tree_sitter::QueryMatch<'query, 'tree>> {
        cursor.inner.matches(&self.inner, node.inner, source)
    }

    #[inline]
    pub fn capture_names(&self) -> Vec<&str> {
        self.inner.capture_names().to_vec()
    }

    #[inline]
    pub fn general_predicates(&self, index: usize) -> Vec<QueryPredicate<'_>> {
        self.inner
            .general_predicates(index)
            .iter()
            .map(Into::into)
            .collect()
    }

    #[inline]
    pub fn property_settings(&self, index: usize) -> Vec<&tree_sitter::QueryProperty> {
        self.inner.property_settings(index).iter().collect()
    }

    #[inline]
    pub fn pattern_count(&self) -> usize {
        self.inner.pattern_count()
    }

    #[inline]
    pub fn disable_pattern(&mut self, index: usize) {
        self.inner.disable_pattern(index)
    }

    #[inline]
    pub fn start_byte_for_pattern(&self, pattern_index: usize) -> usize {
        self.inner.start_byte_for_pattern(pattern_index)
    }

    #[inline]
    pub fn end_byte_for_pattern(&self, pattern_index: usize) -> usize {
        self.inner.end_byte_for_pattern(pattern_index)
    }
}

impl std::fmt::Debug for Query {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, fmt)
    }
}

impl From<tree_sitter::Query> for Query {
    #[inline]
    fn from(inner: tree_sitter::Query) -> Self {
        Self { inner }
    }
}

impl std::panic::RefUnwindSafe for Query {}

unsafe impl Send for Query {}

unsafe impl Sync for Query {}

impl Unpin for Query {}

impl std::panic::UnwindSafe for Query {}
