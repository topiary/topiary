#[cfg(not(target_arch = "wasm32"))]
mod native {
    use crate::{
        input_edit::InputEdit, language::LanguageRef, point::Point, range::Range,
        tree_cursor::TreeCursor,
    };
    use delegate::delegate;
    use std::{borrow::Cow, convert::TryFrom};

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    pub struct Node<'tree> {
        pub(crate) inner: tree_sitter::Node<'tree>,
    }

    impl<'tree> Node<'tree> {
        delegate! {
            // Wrap the `tree_sitter` result in the corresponding facade type.
            #[into]
            to self.inner {
                pub fn end_position(&self) -> Point;
                pub fn kind(&self) -> Cow<'_, str>;
                pub fn language(&self) -> LanguageRef<'_>;
                pub fn range(&self) -> Range;
                pub fn start_position(&self) -> Point;
                pub fn walk(&self) -> TreeCursor<'tree>;
            }
            // Same, but for results wrapped in `Option`/`Result`.
            #[expr($.map(Into::into))]
            to self.inner {
                pub fn child(&self, i: u32) -> Option<Self>;
                pub fn child_by_field_id(&self, field_id: u16) -> Option<Self>;
                pub fn child_by_field_name(&self, field_name: impl AsRef<[u8]>) -> Option<Self>;
                pub fn named_child(&self, i: u32) -> Option<Self>;
                pub fn next_named_sibling(&self) -> Option<Self>;
                pub fn next_sibling(&self) -> Option<Self>;
                pub fn parent(&self) -> Option<Self>;
                pub fn prev_named_sibling(&self) -> Option<Self>;
                pub fn prev_sibling(&self) -> Option<Self>;
                pub fn utf8_text<'a>(
                    &self,
                    source: &'a [u8],
                ) -> Result<Cow<'a, str>, std::str::Utf8Error>;
            }
            // `tree_sitter` counts/offsets are `usize`; the facade uses `u32`
            // to match the `web-tree-sitter` API.
            #[expr(u32::try_from($).unwrap())]
            to self.inner {
                pub fn child_count(&self) -> u32;
                pub fn end_byte(&self) -> u32;
                pub fn named_child_count(&self) -> u32;
                pub fn start_byte(&self) -> u32;
            }
            to self.inner.language() {
                #[call(name)]
                pub fn language_name(&self) -> Option<&'static str>;
            }
        }

        #[inline]
        pub fn children<'a>(
            &self,
            cursor: &'a mut TreeCursor<'tree>,
        ) -> impl ExactSizeIterator<Item = Node<'tree>> + 'a {
            self.inner.children(&mut cursor.inner).map(Into::into)
        }

        #[inline]
        pub fn children_by_field_id<'a>(
            &self,
            field_id: std::num::NonZeroU16,
            cursor: &'a mut TreeCursor<'tree>,
        ) -> impl Iterator<Item = Node<'tree>> + 'a {
            self.inner
                .children_by_field_id(field_id, &mut cursor.inner)
                .map(Into::into)
        }

        #[inline]
        pub fn children_by_field_name<'a>(
            &self,
            field_name: &str,
            cursor: &'a mut TreeCursor<'tree>,
        ) -> impl Iterator<Item = Node<'tree>> + 'a {
            self.inner
                .children_by_field_name(field_name, &mut cursor.inner)
                .map(Into::into)
        }

        #[inline]
        pub fn descendant_for_byte_range(&self, start: u32, end: u32) -> Option<Self> {
            self.inner
                .descendant_for_byte_range(start as usize, end as usize)
                .map(Into::into)
        }

        #[inline]
        pub fn descendant_for_point_range(&self, start: Point, end: Point) -> Option<Self> {
            self.inner
                .descendant_for_point_range(start.inner, end.inner)
                .map(Into::into)
        }

        #[inline]
        pub fn edit(&mut self, edit: &InputEdit) {
            self.inner.edit(&edit.inner);
        }

        #[inline]
        pub fn is_extra(&self) -> bool {
            self.inner.is_named()
        }

        #[inline]
        pub fn named_children<'a>(
            &self,
            cursor: &'a mut TreeCursor<'tree>,
        ) -> impl ExactSizeIterator<Item = Node<'tree>> + 'a {
            self.inner.named_children(&mut cursor.inner).map(Into::into)
        }

        #[inline]
        pub fn named_descendant_for_byte_range(&self, start: u32, end: u32) -> Option<Self> {
            self.inner
                .named_descendant_for_byte_range(start as usize, end as usize)
                .map(Into::into)
        }

        #[inline]
        pub fn named_descendant_for_point_range(&self, start: Point, end: Point) -> Option<Self> {
            self.inner
                .named_descendant_for_point_range(start.inner, end.inner)
                .map(Into::into)
        }
    }

    impl std::fmt::Debug for Node<'_> {
        fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
            std::fmt::Debug::fmt(&self.inner, fmt)
        }
    }

    impl<'tree> std::ops::Deref for Node<'tree> {
        type Target = tree_sitter::Node<'tree>;

        #[inline]
        fn deref(&self) -> &Self::Target {
            &self.inner
        }
    }

    impl<'tree> From<tree_sitter::Node<'tree>> for Node<'tree> {
        #[inline]
        fn from(inner: tree_sitter::Node<'tree>) -> Self {
            Node { inner }
        }
    }

    impl Ord for Node<'_> {
        fn cmp(&self, that: &Self) -> std::cmp::Ordering {
            let this = self.id();
            let that = that.id();
            this.cmp(&that)
        }
    }

    impl<'a> PartialOrd for Node<'a> {
        fn partial_cmp(&self, that: &Node<'a>) -> Option<std::cmp::Ordering> {
            Some(self.cmp(that))
        }
    }

    impl std::panic::RefUnwindSafe for Node<'_> {}

    impl Unpin for Node<'_> {}

    impl std::panic::UnwindSafe for Node<'_> {}
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

#[cfg(target_arch = "wasm32")]
mod wasm {
    use crate::{input_edit::InputEdit, point::Point, range::Range, tree_cursor::TreeCursor};
    use delegate::delegate;
    use std::borrow::Cow;
    use topiary_web_tree_sitter_sys::SyntaxNode;
    use wasm_bindgen::{JsCast, prelude::*};

    #[derive(Clone, Eq, Hash, PartialEq)]
    pub struct Node<'tree> {
        pub(crate) inner: SyntaxNode,
        pub(crate) phantom: std::marker::PhantomData<&'tree ()>,
    }

    impl<'tree> Node<'tree> {
        delegate! {
            // Wrap the `web-tree-sitter` result in the corresponding facade type.
            #[into]
            to self.inner {
                pub fn end_position(&self) -> Point;
                pub fn start_position(&self) -> Point;
                pub fn walk(&self) -> TreeCursor<'tree>;
                // FIXME: check that this is correct
                #[allow(clippy::wrong_self_convention)]
                #[call(to_string)]
                pub fn to_sexp(&self) -> String;
            }
            // Same, but for results wrapped in `Option`.
            #[expr($.map(Into::into))]
            to self.inner {
                pub fn child(&self, i: u32) -> Option<Self>;
                #[call(child_for_field_id)]
                pub fn child_by_field_id(&self, field_id: u16) -> Option<Self>;
                #[call(descendant_for_index_range)]
                pub fn descendant_for_byte_range(&self, start: u32, end: u32) -> Option<Self>;
                pub fn named_child(&self, i: u32) -> Option<Self>;
                #[call(named_descendant_for_index_range)]
                pub fn named_descendant_for_byte_range(&self, start: u32, end: u32)
                    -> Option<Self>;
                pub fn next_named_sibling(&self) -> Option<Self>;
                pub fn next_sibling(&self) -> Option<Self>;
                pub fn parent(&self) -> Option<Self>;
                #[call(previous_named_sibling)]
                pub fn prev_named_sibling(&self) -> Option<Self>;
                #[call(previous_sibling)]
                pub fn prev_sibling(&self) -> Option<Self>;
            }
            to self.inner {
                // FIXME: this returns end character offset instead of byte offset
                #[call(end_index)]
                pub fn end_byte(&self) -> u32;
                // FIXME: this returns start character offset instead of byte offset
                #[call(start_index)]
                pub fn start_byte(&self) -> u32;
                #[call(type_id)]
                pub fn kind_id(&self) -> u16;
                #[expr($ as usize)]
                pub fn id(&self) -> usize;
            }
        }

        // FIXME: check that this is correct
        #[inline]
        pub fn byte_range(&self) -> std::ops::Range<usize> {
            let start = self
                .inner
                .start_index()
                .try_into()
                .expect("`usize` and `u32` should be the same on `wasm32`.");
            let end = self
                .inner
                .end_index()
                .try_into()
                .expect("`usize` and `u32` should be the same on `wasm32`.");
            start..end
        }

        #[inline]
        pub fn child_by_field_name(&self, field_name: impl AsRef<[u8]>) -> Option<Self> {
            let field_name = field_name.as_ref();
            let field_name = unsafe { std::str::from_utf8_unchecked(field_name) };
            self.inner.child_for_field_name(field_name).map(Into::into)
        }

        #[inline]
        pub fn children<'a>(
            &self,
            _cursor: &'a mut TreeCursor<'tree>,
        ) -> impl ExactSizeIterator<Item = Node<'tree>> + 'a {
            self.inner
                .children()
                .into_vec()
                .into_iter()
                .map(|value| value.unchecked_into::<SyntaxNode>().into())
        }

        pub fn children_by_field_id<'a>(
            &self,
            field_id: u16,
            cursor: &'a mut TreeCursor<'tree>,
        ) -> impl Iterator<Item = Node<'tree>> + 'a {
            cursor.reset(self.clone());
            cursor.goto_first_child();
            std::iter::from_fn(move || {
                while cursor.field_id() != Some(field_id) {
                    if !cursor.goto_next_sibling() {
                        return None;
                    }
                }
                let result = cursor.node();
                Some(result)
            })
        }

        pub fn children_by_field_name<'a>(
            &self,
            field_name: &'a str,
            cursor: &'a mut TreeCursor<'tree>,
        ) -> impl Iterator<Item = Node<'tree>> + 'a {
            cursor.reset(self.clone());
            cursor.goto_first_child();
            std::iter::from_fn(move || {
                while cursor.field_name() != Some(field_name.into()) {
                    if !cursor.goto_next_sibling() {
                        return None;
                    }
                }
                let result = cursor.node();
                Some(result)
            })
        }

        #[inline]
        pub fn descendant_for_point_range(&self, start: Point, end: Point) -> Option<Self> {
            self.inner
                .descendant_for_position_range(&start.inner, &end.inner)
                .map(Into::into)
        }

        #[inline]
        pub fn edit(&mut self, _edit: &InputEdit) {
            unimplemented!()
        }

        #[inline]
        pub fn is_error(&self) -> bool {
            self.kind_id() == u16::MAX
        }

        #[inline]
        pub fn is_extra(&self) -> bool {
            unimplemented!()
        }

        #[inline]
        pub fn kind(&self) -> Cow<str> {
            From::<String>::from(self.inner.type_().into())
        }

        #[inline]
        pub fn named_children<'a>(
            &self,
            _cursor: &'a mut TreeCursor<'tree>,
        ) -> impl ExactSizeIterator<Item = Node<'tree>> + 'a {
            self.inner
                .named_children()
                .into_vec()
                .into_iter()
                .map(|value| value.unchecked_into::<SyntaxNode>().into())
        }

        #[inline]
        pub fn named_descendant_for_point_range(&self, start: Point, end: Point) -> Option<Self> {
            self.inner
                .named_descendant_for_position_range(&start.inner, &end.inner)
                .map(Into::into)
        }

        // FIXME: check that this is correct
        #[inline]
        pub fn range(&self) -> Range {
            let start_position = self.inner.start_position();
            let end_position = self.inner.end_position();
            let start_index = self.inner.start_index();
            let end_index = self.inner.end_index();
            topiary_web_tree_sitter_sys::Range::new(
                &start_position,
                &end_position,
                start_index,
                end_index,
            )
            .into()
        }

        // source should not be used in wasm because start_byte is character offset instead of byte offset
        // this is caused by different string encoding in JS and Rust
        #[inline]
        pub fn utf8_text<'a>(
            &self,
            _source: &'a [u8],
        ) -> Result<Cow<'a, str>, std::str::Utf8Error> {
            Ok(self.inner.text().as_string().unwrap().into())
        }

        #[inline]
        pub fn utf16_text<'a>(&self, _source: &'a [u16]) -> &'a [u16] {
            unimplemented!()
        }
    }

    impl<'tree> std::fmt::Debug for Node<'tree> {
        fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
            std::fmt::Debug::fmt(&self.inner, fmt)
        }
    }

    impl<'tree> std::ops::Deref for Node<'tree> {
        type Target = SyntaxNode;

        #[inline]
        fn deref(&self) -> &Self::Target {
            &self.inner
        }
    }

    impl<'tree> From<SyntaxNode> for Node<'tree> {
        #[inline]
        fn from(inner: SyntaxNode) -> Self {
            let phantom = std::marker::PhantomData;
            Node { inner, phantom }
        }
    }

    pub struct NodeIterator<'tree, 'a> {
        pub(crate) inner: Box<dyn Iterator<Item = Node<'tree>> + 'a>,
    }

    impl<'tree, 'a> Iterator for NodeIterator<'tree, 'a> {
        type Item = Node<'tree>;

        fn next(&mut self) -> Option<Self::Item> {
            self.inner.next()
        }
    }

    pub struct NodeExactSizeIterator<'tree> {
        inner: Box<[JsValue]>,
        index: usize,
        phantom: std::marker::PhantomData<&'tree ()>,
    }

    impl<'tree> Iterator for NodeExactSizeIterator<'tree> {
        type Item = Node<'tree>;

        fn next(&mut self) -> Option<Self::Item> {
            let node = self.inner[self.index]
                .clone()
                .unchecked_into::<SyntaxNode>();
            Some(node.into())
        }
    }

    impl<'tree> ExactSizeIterator for NodeExactSizeIterator<'tree> {
        fn len(&self) -> usize {
            self.inner.len()
        }
    }

    impl<'a> Ord for Node<'a> {
        fn cmp(&self, that: &Self) -> std::cmp::Ordering {
            let this = self.id();
            let that = that.id();
            this.cmp(&that)
        }
    }

    impl<'a> PartialOrd for Node<'a> {
        fn partial_cmp(&self, that: &Node<'a>) -> Option<std::cmp::Ordering> {
            Some(self.cmp(that))
        }
    }

    impl<'a> std::panic::RefUnwindSafe for Node<'a> {}

    impl<'a> Unpin for Node<'a> {}

    impl<'a> std::panic::UnwindSafe for Node<'a> {}
}

#[cfg(target_arch = "wasm32")]
pub use wasm::*;
