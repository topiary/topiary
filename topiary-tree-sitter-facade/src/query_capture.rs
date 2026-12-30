use crate::node::Node;
use std::borrow::Cow;

#[derive(Clone)]
pub struct QueryCapture<'a> {
    pub(crate) inner: tree_sitter::QueryCapture<'a>,
}

impl QueryCapture<'_> {
    #[inline]
    pub fn node(&self) -> Node<'_> {
        self.inner.node.into()
    }

    #[inline]
    pub fn name<'s>(&self, capture_names: &'s [&str]) -> Cow<'s, str> {
        let index: usize = self.inner.index as usize;
        Cow::Borrowed(capture_names[index])
    }
}

impl std::fmt::Debug for QueryCapture<'_> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, fmt)
    }
}

impl<'a> From<&tree_sitter::QueryCapture<'a>> for QueryCapture<'a> {
    #[inline]
    fn from(inner: &tree_sitter::QueryCapture<'a>) -> Self {
        Self { inner: *inner }
    }
}

impl<'tree> From<tree_sitter::QueryCapture<'tree>> for QueryCapture<'tree> {
    #[inline]
    fn from(inner: tree_sitter::QueryCapture<'tree>) -> Self {
        Self { inner }
    }
}

impl std::panic::RefUnwindSafe for QueryCapture<'_> {}

impl Unpin for QueryCapture<'_> {}

impl std::panic::UnwindSafe for QueryCapture<'_> {}
