//! The pieces every tool here needs: reading the shared parts of `config.toml`,
//! choosing which copy of it to read from `mdbook-runtime.toml`, naming workspaces,
//! filling prompt templates, running shell commands, and printing an error's
//! whole chain.
//!
//! Most of this either cannot fail or answers with an `Option`, which keeps
//! this crate out of the binaries' error enums entirely. Reading a config
//! properly can fail, so that stays with the binary doing it, which already
//! has an error for it. Two parts own an error type after all — running
//! commands (`run`) and answering the runtime selection (`runtime`) — and the
//! binaries carry each with a transparent `#[from]` variant.

pub mod config;
pub mod error;
pub mod passes;
pub mod prompt;
pub mod run;
pub mod runtime;

#[cfg(test)]
mod tests;
