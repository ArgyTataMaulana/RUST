//! Core simulation library for ECHO-LOOP.
//!
//! All game logic is intentionally decoupled from rendering so it can be
//! tested deterministically without creating a window.

pub mod echo;
pub mod input;
pub mod level;
pub mod levels;
pub mod math;
pub mod mechanisms;
pub mod particles;
pub mod player;
pub mod tile;
pub mod world;
