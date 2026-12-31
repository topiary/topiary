// FIXME: make .logger() return type uniform

use crate::{
    error::{IncludedRangesError, LanguageError, ParserError},
    language::{Language, LanguageRef},
    logger::{Logger, LoggerReturn},
    point::Point,
    range::Range,
    tree::Tree,
};
use std::convert::TryFrom;

pub struct Parser {
    inner: tree_sitter::Parser,
}

impl Parser {
    #[inline]
    pub fn new() -> Result<Self, ParserError> {
        let inner = tree_sitter::Parser::new();
        Ok(Self { inner })
    }

    #[inline]
    pub fn language(&self) -> Option<LanguageRef<'_>> {
        self.inner.language().map(Into::into)
    }

    #[inline]
    pub fn logger(&self) -> Option<LoggerReturn<'_, '_>> {
        self.inner.logger().map(LoggerReturn::new)
    }

    #[inline]
    pub fn parse(
        &mut self,
        text: impl AsRef<[u8]>,
        old_tree: Option<&Tree>,
    ) -> Result<Option<Tree>, ParserError> {
        let old_tree = old_tree.map(|tree| &tree.inner);
        Ok(self.inner.parse(text, old_tree).map(Into::into))
    }

    #[inline]
    pub fn parse_utf16(
        &mut self,
        text: impl AsRef<[u16]>,
        old_tree: Option<&Tree>,
    ) -> Result<Option<Tree>, ParserError> {
        let old_tree = old_tree.map(|tree| &tree.inner);
        Ok(self.inner.parse_utf16_le(text, old_tree).map(Into::into))
    }

    #[inline]
    pub fn parse_utf16_with<T>(
        &mut self,
        mut callback: impl FnMut(u32, Point) -> T,
        old_tree: Option<&Tree>,
    ) -> Result<Option<Tree>, ParserError>
    where
        T: AsRef<[u16]>,
    {
        let mut callback =
            |offset, inner| callback(u32::try_from(offset).unwrap(), Point { inner });
        let old_tree = old_tree.map(|tree| &tree.inner);
        Ok(self
            .inner
            .parse_utf16_le_with_options(&mut callback, old_tree, None)
            .map(Into::into))
    }

    #[inline]
    pub fn parse_with<T>(
        &mut self,
        mut callback: impl FnMut(u32, Point) -> T + 'static,
        old_tree: Option<&Tree>,
    ) -> Result<Option<Tree>, ParserError>
    where
        T: AsRef<[u8]>,
    {
        let mut callback =
            |offset, inner| callback(u32::try_from(offset).unwrap(), Point { inner });
        let old_tree = old_tree.map(|tree| &tree.inner);
        Ok(self
            .inner
            .parse_with_options(&mut callback, old_tree, None)
            .map(Into::into))
    }

    #[cfg(unix)]
    #[inline]
    pub fn print_dot_graphs(&mut self, file: &impl std::os::unix::io::AsRawFd) {
        self.inner.print_dot_graphs(file)
    }

    #[inline]
    pub fn reset(&mut self) {
        self.inner.reset()
    }

    #[inline]
    pub fn set_included_ranges(&mut self, ranges: &[Range]) -> Result<(), IncludedRangesError> {
        let ranges = ranges.iter().map(|range| range.inner).collect::<Vec<_>>();
        self.inner.set_included_ranges(&ranges).map_err(Into::into)
    }

    #[inline]
    pub fn set_language(&mut self, language: &Language) -> Result<(), LanguageError> {
        self.inner.set_language(&language.inner).map_err(Into::into)
    }

    #[inline]
    pub fn set_logger(&mut self, logger: Option<Logger<'static>>) {
        self.inner.set_logger(logger)
    }
}

impl From<tree_sitter::Parser> for Parser {
    #[inline]
    fn from(inner: tree_sitter::Parser) -> Self {
        Self { inner }
    }
}

impl std::panic::RefUnwindSafe for Parser {}

unsafe impl Send for Parser {}

impl Unpin for Parser {}

impl std::panic::UnwindSafe for Parser {}
