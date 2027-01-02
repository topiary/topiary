#[cfg(not(target_arch = "wasm32"))]
mod native {
    use delegate::delegate;
    use std::{borrow::Cow, convert::TryFrom};

    pub struct LanguageRef<'a> {
        pub(crate) inner: tree_sitter::LanguageRef<'a>,
    }

    impl<'a> std::ops::Deref for LanguageRef<'a> {
        type Target = tree_sitter::LanguageRef<'a>;

        #[inline]
        fn deref(&self) -> &Self::Target {
            &self.inner
        }
    }

    impl<'a> From<tree_sitter::LanguageRef<'a>> for LanguageRef<'a> {
        fn from(inner: tree_sitter::LanguageRef<'a>) -> Self {
            LanguageRef { inner }
        }
    }

    #[derive(Clone, Eq, PartialEq)]
    pub struct Language {
        pub(crate) inner: tree_sitter::Language,
    }

    impl Language {
        delegate! {
            #[expr($.map(Into::into))]
            to self.inner {
                pub fn field_name_for_id(&self, field_id: u16) -> Option<Cow<'_, str>>;
                pub fn node_kind_for_id(&self, id: u16) -> Option<Cow<'_, str>>;
            }
            // `tree_sitter` counts are `usize`; the facade uses the narrower
            // types of the `web-tree-sitter` API.
            to self.inner {
                #[expr(u16::try_from($).unwrap())]
                pub fn field_count(&self) -> u16;
                #[expr(u16::try_from($).unwrap())]
                pub fn node_kind_count(&self) -> u16;
                #[call(abi_version)]
                #[expr(u32::try_from($).unwrap())]
                pub fn version(&self) -> u32;
            }
        }
    }

    impl std::fmt::Debug for Language {
        fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
            std::fmt::Debug::fmt(&self.inner, fmt)
        }
    }

    impl std::ops::Deref for Language {
        type Target = tree_sitter::Language;

        #[inline]
        fn deref(&self) -> &Self::Target {
            &self.inner
        }
    }

    impl From<tree_sitter::Language> for Language {
        #[inline]
        fn from(inner: tree_sitter::Language) -> Self {
            Self { inner }
        }
    }

    impl From<tree_sitter_language::LanguageFn> for Language {
        #[inline]
        fn from(inner: tree_sitter_language::LanguageFn) -> Self {
            Language::from(tree_sitter::Language::new(inner))
        }
    }

    impl std::panic::RefUnwindSafe for Language {}

    unsafe impl Send for Language {}

    unsafe impl Sync for Language {}

    impl Unpin for Language {}

    impl std::panic::UnwindSafe for Language {}
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

#[cfg(target_arch = "wasm32")]
mod wasm {
    use delegate::delegate;
    use std::borrow::Cow;

    #[derive(Clone, PartialEq)]
    pub struct Language {
        pub(crate) inner: topiary_web_tree_sitter_sys::Language,
    }

    impl Language {
        #[inline]
        pub fn field_id_for_name(&self, field_name: impl AsRef<[u8]>) -> Option<u16> {
            let field_name = field_name.as_ref();
            let field_name = unsafe { std::str::from_utf8_unchecked(field_name) };
            self.inner.field_id_for_name(field_name)
        }

        delegate! {
            #[expr($.map(Into::into))]
            to self.inner {
                pub fn field_name_for_id(&self, field_id: u16) -> Option<Cow<str>>;
                pub fn node_kind_for_id(&self, id: u16) -> Option<Cow<str>>;
            }
        }
    }

    impl std::fmt::Debug for Language {
        fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
            std::fmt::Debug::fmt(&self.inner, fmt)
        }
    }

    impl std::ops::Deref for Language {
        type Target = topiary_web_tree_sitter_sys::Language;

        #[inline]
        fn deref(&self) -> &Self::Target {
            &self.inner
        }
    }

    impl From<topiary_web_tree_sitter_sys::Language> for Language {
        #[inline]
        fn from(inner: topiary_web_tree_sitter_sys::Language) -> Self {
            Self { inner }
        }
    }

    impl std::panic::RefUnwindSafe for Language {}

    unsafe impl Send for Language {}

    unsafe impl Sync for Language {}

    impl Unpin for Language {}

    impl std::panic::UnwindSafe for Language {}
}

#[cfg(target_arch = "wasm32")]
pub use wasm::*;
