#[derive(Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Point {
    pub(crate) inner: tree_sitter::Point,
}

impl Point {
    #[inline]
    pub fn new(row: u32, column: u32) -> Self {
        tree_sitter::Point::new(row as usize, column as usize).into()
    }

    #[inline]
    pub fn column(&self) -> u32 {
        // we don't expect files to have more than 2^32 lines
        self.inner.column as u32
    }

    #[inline]
    pub fn row(&self) -> u32 {
        self.inner.row as u32
    }
}

impl std::fmt::Debug for Point {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, fmt)
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.inner, fmt)
    }
}

impl Default for Point {
    fn default() -> Self {
        let row = Default::default();
        let column = Default::default();
        Self::new(row, column)
    }
}

impl From<tree_sitter::Point> for Point {
    #[inline]
    fn from(inner: tree_sitter::Point) -> Self {
        Self { inner }
    }
}

impl std::panic::RefUnwindSafe for Point {}

unsafe impl Send for Point {}

unsafe impl Sync for Point {}

impl Unpin for Point {}

impl std::panic::UnwindSafe for Point {}
