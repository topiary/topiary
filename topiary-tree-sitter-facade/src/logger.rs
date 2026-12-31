pub type LogType = tree_sitter::LogType;

pub type Logger<'a> = Box<dyn FnMut(LogType, &str) + Send + 'a>;

pub struct LoggerReturn<'a, 's> {
    #[allow(clippy::borrowed_box, clippy::type_complexity)]
    pub inner: &'s Logger<'a>,
}

impl<'a, 's> LoggerReturn<'a, 's> {
    #[allow(clippy::borrowed_box, clippy::type_complexity)]
    #[inline]
    pub(crate) fn new(inner: &'s Logger<'a>) -> Self {
        Self { inner }
    }
}
