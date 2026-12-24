//! # CLI::Run::Inspect: the read-only verb handlers
//!
//! ## Contract
//!
//! - Declares `Atlas`, `Dialects`, `Project`, `Resolve` and `Scan`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the verbs.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub(super) mod Atlas;

pub(super) mod Dialects;

pub(super) mod Project;

pub(super) mod Resolve;

pub(super) mod Scan;
