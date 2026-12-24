//! # CLI::Run::Artifact: the artifact and publish verb handlers
//!
//! ## Contract
//!
//! - Declares `Catalog`, `Generation`, `Publish` and `Recurse`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the verbs.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub(super) mod Catalog;

pub(super) mod Generation;

pub(super) mod Publish;

pub(super) mod Recurse;
