#[cfg(not(target_arch = "wasm32"))]
mod native {
    use crate::node::Node;
    use delegate::delegate;
    use std::{borrow::Cow, convert::TryFrom};

    #[derive(Clone)]
    pub struct TreeCursor<'a> {
        pub(crate) inner: tree_sitter::TreeCursor<'a>,
    }

    impl<'a> TreeCursor<'a> {
        delegate! {
            to self.inner {
                #[expr($.map(Into::into))]
                pub fn field_name(&self) -> Option<Cow<'_, str>>;
                #[into]
                pub fn node(&self) -> Node<'a>;
            }
        }

        #[inline]
        pub fn goto_first_child_for_byte(&mut self, index: u32) -> Option<u32> {
            let index = index as usize;
            self.inner
                .goto_first_child_for_byte(index)
                .map(|i| u32::try_from(i).unwrap())
        }

        #[inline]
        pub fn reset(&mut self, node: Node<'a>) {
            self.inner.reset(node.inner);
        }
    }

    impl<'a> std::ops::Deref for TreeCursor<'a> {
        type Target = tree_sitter::TreeCursor<'a>;

        #[inline]
        fn deref(&self) -> &Self::Target {
            &self.inner
        }
    }

    impl std::ops::DerefMut for TreeCursor<'_> {
        #[inline]
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.inner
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
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

#[cfg(target_arch = "wasm32")]
mod wasm {
    use crate::node::Node;
    use delegate::delegate;
    use std::borrow::Cow;

    #[derive(Clone)]
    pub struct TreeCursor<'a> {
        pub(crate) inner: topiary_web_tree_sitter_sys::TreeCursor,
        pub(crate) phantom: std::marker::PhantomData<&'a ()>,
    }

    impl<'a> TreeCursor<'a> {
        delegate! {
            to self.inner {
                #[call(current_field_id)]
                pub fn field_id(&self) -> Option<u16>;
                pub fn goto_first_child(&mut self) -> bool;
                pub fn goto_next_sibling(&mut self) -> bool;
                pub fn goto_parent(&mut self) -> bool;
                #[into]
                #[call(current_node)]
                pub fn node(&self) -> Node<'a>;
            }
        }

        #[inline]
        pub fn field_name(&self) -> Option<Cow<str>> {
            self.inner
                .current_field_name()
                .map(|name| From::<String>::from(name.into()))
        }

        #[inline]
        pub fn reset(&mut self, node: Node<'a>) {
            self.inner.reset(&node.inner);
        }
    }

    impl<'a> Drop for TreeCursor<'a> {
        fn drop(&mut self) {
            self.inner.delete();
        }
    }

    impl<'a> From<topiary_web_tree_sitter_sys::TreeCursor> for TreeCursor<'a> {
        #[inline]
        fn from(inner: topiary_web_tree_sitter_sys::TreeCursor) -> Self {
            let phantom = std::marker::PhantomData;
            Self { inner, phantom }
        }
    }

    impl<'a> std::panic::RefUnwindSafe for TreeCursor<'a> {}

    impl<'a> Unpin for TreeCursor<'a> {}

    impl<'a> std::panic::UnwindSafe for TreeCursor<'a> {}
}

#[cfg(target_arch = "wasm32")]
pub use wasm::*;
