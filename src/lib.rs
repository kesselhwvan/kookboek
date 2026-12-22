//! The cookbook: Markdown recipes in `recepten/` become a PDF (the
//! command line, feature `cli`) and an app for the phone that runs in the
//! browser, offline (the module `app`, built for WebAssembly with feature
//! `app`). Both read the recipes with `source`.

pub mod app;
pub mod book;
pub mod format;
pub mod ingredient;
pub mod lang;
pub mod plan;
pub mod source;

#[cfg(feature = "cli")]
pub mod commands;
#[cfg(feature = "cli")]
pub mod jsonld;
#[cfg(feature = "cli")]
mod pdf;
