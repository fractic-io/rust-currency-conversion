#![doc = include_str!("../README.md")]

mod r#impl;
pub(crate) use r#impl::data;
pub(crate) use r#impl::domain;
pub(crate) use r#impl::exports::*;

mod context;
mod errors;
mod util;

mod hdr;
pub use hdr::*;
