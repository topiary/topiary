use crate::node::Node;
use std::{borrow::Cow, convert::TryFrom};

#[derive(Clone)]
pub struct TreeCursor<'a> {
    pub(crate) inner: tree_sitter::TreeCursor<'a>,
}

impl<'a> TreeCursor<'a> {
    #[inline]
    pub fn field_id(&self) -> Option<std::num::NonZeroU16> {
        self.inner.field_id()
    }

    #[inline]
    pub fn field_name(&self) -> Option<Cow<'_, str>> {
        self.inner.field_name().map(Into::into)
    }

    #[inline]
    pub fn goto_first_child(&mut self) -> bool {
        self.inner.goto_first_child()
    }

    #[inline]
    pub fn goto_first_child_for_byte(&mut self, index: u32) -> Option<u32> {
        let index = index as usize;
        self.inner
            .goto_first_child_for_byte(index)
            .map(|i| u32::try_from(i).unwrap())
    }

    #[inline]
    pub fn goto_next_sibling(&mut self) -> bool {
        self.inner.goto_next_sibling()
    }

    #[inline]
    pub fn goto_parent(&mut self) -> bool {
        self.inner.goto_parent()
    }

    #[inline]
    pub fn node(&self) -> Node<'a> {
        let inner = self.inner.node();
        Node { inner }
    }

    #[inline]
    pub fn reset(&mut self, node: Node<'a>) {
        self.inner.reset(node.inner);
    }
}

impl<'a> From<tree_sitter::TreeCursor<'a>> for TreeCursor<'a> {
    #[inline]
    fn from(inner: tree_sitter::TreeCursor<'a>) -> Self {
        Self { inner }
    }
}

impl std::panic::RefUnwindSafe for TreeCursor<'_> {}

impl Unpin for TreeCursor<'_> {}

impl std::panic::UnwindSafe for TreeCursor<'_> {}
