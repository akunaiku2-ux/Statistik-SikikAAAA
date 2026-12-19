//! Cross-tabulation methods separated by catalog ID.

mod association;

pub(crate) use association::run_crosstabs;
