#![expect(clippy::pub_use, reason = "The inner structure should be hidden")]

pub(crate) mod lrc;
pub(crate) mod message;
pub(crate) mod message_line;
pub(crate) mod messages;
pub(crate) mod param_type;
pub(crate) mod piece;
pub(crate) mod raw;
#[cfg(any(feature = "yaml", feature = "json"))]
pub(crate) mod serde;

pub use message::{Message, MessageIter};
pub use messages::{Messages, MessagesIter};
#[cfg(any(feature = "yaml", feature = "json"))]
pub use serde::MessagesAsTree;
