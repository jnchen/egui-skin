//! Selectable values with optional display labels.

use std::fmt;

/// One option in a Select, Tabs, Segmented, or RadioGroup.
///
/// Build from a value (`T: Display`) or from a `(value, label)` pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice<T> {
    pub value: T,
    pub label: String,
}

impl<T> Choice<T> {
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
        }
    }
}

impl<T: fmt::Display> From<T> for Choice<T> {
    fn from(value: T) -> Self {
        let label = value.to_string();
        Self { value, label }
    }
}

impl<T, L: Into<String>> From<(T, L)> for Choice<T> {
    fn from((value, label): (T, L)) -> Self {
        Self {
            value,
            label: label.into(),
        }
    }
}

pub(crate) fn collect_choices<T, I>(options: I) -> Vec<Choice<T>>
where
    I: IntoIterator,
    I::Item: Into<Choice<T>>,
{
    options.into_iter().map(Into::into).collect()
}

pub(crate) fn index_of<T: PartialEq>(choices: &[Choice<T>], selected: &T) -> Option<usize> {
    choices.iter().position(|choice| choice.value == *selected)
}
