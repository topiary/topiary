use crate::{Point, Range};

#[derive(Eq, PartialEq)]
pub struct IncludedRangesError {
    pub(crate) inner: tree_sitter::IncludedRangesError,
}

impl std::fmt::Debug for IncludedRangesError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, fmt)
    }
}

impl std::fmt::Display for IncludedRangesError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(fmt, "{:?}", self.inner)
    }
}

impl std::error::Error for IncludedRangesError {}

impl From<tree_sitter::IncludedRangesError> for IncludedRangesError {
    #[inline]
    fn from(inner: tree_sitter::IncludedRangesError) -> Self {
        Self { inner }
    }
}

unsafe impl Send for IncludedRangesError {}

unsafe impl Sync for IncludedRangesError {}

#[derive(Eq, PartialEq)]
pub struct QueryError {
    pub(crate) inner: tree_sitter::QueryError,
    pub range: Range,
}

impl std::fmt::Debug for QueryError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, fmt)
    }
}

impl std::fmt::Display for QueryError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(fmt, "{}", self.inner)
    }
}

impl std::error::Error for QueryError {}

impl QueryError {
    #[inline]
    pub(crate) fn new(source: &str, inner: tree_sitter::QueryError) -> Self {
        let start_point = Point::new(inner.row as u32, inner.column as u32);
        // [tree_sitter::QueryError] only provides the linewise start of
        // the problematic query and thus we need the original source to find
        // where the line ends
        let range = Range::new_linewise(source, inner.offset as u32, &start_point);
        Self { inner, range }
    }
}

unsafe impl Send for QueryError {}

unsafe impl Sync for QueryError {}

#[derive(Eq, PartialEq)]
pub struct LanguageError {
    pub(crate) inner: tree_sitter::LanguageError,
}

impl std::fmt::Debug for LanguageError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, fmt)
    }
}

impl std::fmt::Display for LanguageError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.inner, fmt)
    }
}

impl std::error::Error for LanguageError {}

impl From<tree_sitter::LanguageError> for LanguageError {
    #[inline]
    fn from(inner: tree_sitter::LanguageError) -> Self {
        Self { inner }
    }
}

unsafe impl Send for LanguageError {}

unsafe impl Sync for LanguageError {}

#[derive(Eq, PartialEq)]
pub struct ParserError {
    pub(crate) inner: std::convert::Infallible,
}

impl std::fmt::Debug for ParserError {
    fn fmt(&self, _fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        unreachable!()
    }
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, _fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        unreachable!()
    }
}

impl std::error::Error for ParserError {}

unsafe impl Send for ParserError {}

unsafe impl Sync for ParserError {}
