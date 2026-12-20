// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! laconic-check's rules as a library, so the fuzz targets in `fuzz/` can call them. The
//! `laconic-check` binary is the supported interface.

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod action;
pub mod completions;
pub mod diff;
pub mod hook;
pub mod instructions;
pub mod lint;
pub mod lsp;
pub mod mcp;
pub mod metrics;
pub mod preserve;
pub mod profile;
pub mod sample;
pub mod sarif;
#[cfg(test)]
mod seeded_faults;
pub mod settings;
pub mod style_pages;
