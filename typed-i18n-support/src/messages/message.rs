use crate::messages::message_line::MessageLine;
use crate::messages::param_type::ParamType;
use alloc::borrow::Cow;
use indexmap::IndexMap;

#[cfg_attr(any(feature = "yaml", feature = "json"), derive(::serde::Serialize))]
pub struct Message<'a> {
    #[cfg_attr(any(feature = "yaml", feature = "json"), serde(flatten))]
    message_lines: IndexMap<Cow<'a, str>, MessageLine<'a>>,
    #[cfg_attr(any(feature = "yaml", feature = "json"), serde(skip))]
    params: Vec<(String, ParamType)>,
    #[cfg_attr(any(feature = "yaml", feature = "json"), serde(skip))]
    path: Vec<Cow<'a, str>>,
}

impl<'a, 'b: 'a> IntoIterator for &'b Message<'a> {
    type Item = (&'a str, &'a str);
    type IntoIter = MessageIter<'a, 'b>;
    fn into_iter(self) -> Self::IntoIter {
        MessageIter {
            inner: self.message_lines.iter(),
        }
    }
}

impl<'a> Message<'a> {
    pub(crate) fn new(
        path: Vec<Cow<'a, str>>,
        params: Vec<(String, ParamType)>,
        message_lines: IndexMap<Cow<'a, str>, MessageLine<'a>>,
    ) -> Self {
        Self {
            message_lines,
            params,
            path,
        }
    }

    #[must_use]
    pub fn iter<'b>(&'b self) -> MessageIter<'a, 'b>
    where
        'b: 'a,
    {
        self.into_iter()
    }

    #[must_use]
    pub fn path(&self) -> &[impl AsRef<str> + 'a] {
        &self.path
    }

    pub(crate) fn params(&self) -> &[(String, ParamType)] {
        &self.params
    }

    pub(crate) fn message_lines(&self) -> &IndexMap<Cow<'a, str>, MessageLine<'a>> {
        &self.message_lines
    }
}

pub struct MessageIter<'a, 'b> {
    #[expect(clippy::absolute_paths, reason = "there are many Iter")]
    inner: indexmap::map::Iter<'b, Cow<'a, str>, MessageLine<'a>>,
}

impl<'a, 'b: 'a> Iterator for MessageIter<'a, 'b> {
    type Item = (&'a str, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner
            .next()
            .map(|(k, v)| (k.as_ref(), v.borrow_line().as_ref()))
    }
}
