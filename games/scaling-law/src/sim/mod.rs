//! The pure game: tables, state and economy, story, endings, and a bot
//! that plays it (balance tests, attract mode).

pub mod bot;
pub mod content;
pub mod endings;
pub mod state;
pub mod story;

pub use state::{Cue, Game, LogKind, Rates, Shop};
