//! # LibraryExchange::Checks: test checks generated from the current codebase
//!
//! ## Contract
//!
//! - `Compatibility::Dialect_Compatibility::Fn(<Dialects>) ->
//!   Vec<Compatibility::Compatibility_Check::CompatibilityCompatibility_Check>`:
//!   four checks per dialect
//!   - self, minor bump, patch bump and major bump - with
//!   `Compatibility::Expected::Fn` computed from the documented version rule,
//!   independent of `Dialect::Compatible_With`.
//! - `Conformance::Export_Conformance::Fn(<Exports>) ->
//!   Vec<Conformance::Conformance_Check::ConformanceConformance_Check>`: one
//!   check per export carrying its id, dialect and operation.
//! - `Conformance::Coverage::Fn(<Dialects>, <Exports>) -> Result<(), String>`:
//!   every dialect has four compatibility checks and every export has a
//!   conformance check.
//! - `Atlas::Atlas_Checks::Fn(<Atlas>) ->
//!   Vec<Atlas::Atlas_Check::AtlasAtlas_Check>` and
//!   `Atlas::Atlas_Coverage::Fn(<Atlas>) -> Result<(), String>`: one check per
//!   atlas node and coverage verification.
//!
//! ## Limits
//!
//! - Checks are generated in memory from scanned declarations; no test file is
//!   written and no store is opened.
//! - The expected compatibility values encode the version policy; changing the
//!   policy requires updating this oracle.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Atlas;

pub mod Compatibility;

pub mod Conformance;
