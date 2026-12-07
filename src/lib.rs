//! Core simulation library for ECHO-LOOP.
//!
//! All game logic is intentionally decoupled from rendering so it can be
//! tested deterministically without creating a window.

pub mod input;
pub mod math;
pub mod player;
pub mod tile;
