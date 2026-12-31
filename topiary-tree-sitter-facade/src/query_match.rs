use crate::query_capture::QueryCapture;
pub use tree_sitter::QueryMatches;

pub trait QueryMatch<'tree> {
    fn pattern_index(&self) -> usize;

    fn captures(&self) -> impl ExactSizeIterator<Item = QueryCapture<'tree>>;
}

impl<'tree> QueryMatch<'tree> for tree_sitter::QueryMatch<'tree, 'tree> {
    #[inline]
    fn pattern_index(&self) -> usize {
        self.pattern_index
    }

    #[inline]
    fn captures(&self) -> impl ExactSizeIterator<Item = QueryCapture<'tree>> {
        self.captures().iter().map(Into::into)
    }
}
