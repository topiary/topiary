use crate::{
    input_edit::InputEdit, language::LanguageRef, node::Node, range::Range, tree_cursor::TreeCursor,
};

#[derive(Clone)]
pub struct Tree {
    pub(crate) inner: tree_sitter::Tree,
}

impl Tree {
    pub fn edit(&mut self, edit: &InputEdit) {
        self.inner.edit(&edit.inner);
    }

    pub fn changed_ranges(&self, other: &Tree) -> impl ExactSizeIterator<Item = Range> {
        self.inner
            .changed_ranges(&other.inner)
            .map(|inner| Range { inner })
    }

    pub fn language(&self) -> LanguageRef<'_> {
        Into::into(self.inner.language())
    }

    pub fn root_node(&self) -> Node<'_> {
        self.inner.root_node().into()
    }

    pub fn walk(&self) -> TreeCursor<'_> {
        self.inner.walk().into()
    }
}

impl std::fmt::Debug for Tree {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, fmt)
    }
}

impl From<tree_sitter::Tree> for Tree {
    #[inline]
    fn from(inner: tree_sitter::Tree) -> Self {
        Self { inner }
    }
}

impl std::panic::RefUnwindSafe for Tree {}

unsafe impl Send for Tree {}

unsafe impl Sync for Tree {}

impl Unpin for Tree {}

impl std::panic::UnwindSafe for Tree {}
