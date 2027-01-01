//! # LibraryExchange::Checks::Compatibility::Dialect_Compatibility: four checks
//!
//! ## Contract
//!
//! - `Fn(Dialects) -> Vec<Compatibility_Check::CompatibilityCheckRow>`: four
//!   checks per dialect - self, minor bump, patch bump and major bump - with
//!   `Expected::Fn` computed from the documented version rule.
//!
//! ## Limits
//!
//! - Skips a dialect whose version fails to parse.

/// Generate four compatibility checks per dialect.
pub fn Fn(Dialects: &[Dialect]) -> Vec<CompatibilityCheckRow> {
	let mut Out: Vec<CompatibilityCheckRow> = Vec::new();

	for Each in Dialects {
		let Some(Consumer) = Version::Parse(&Each.Version) else {
			continue;
		};

		let Minor = Version::New(
			Consumer.Major,
			Consumer.Minor.saturating_add(1),
			None,
		);

		let Patch = Version::New(
			Consumer.Major,
			Consumer.Minor,
			Some(Consumer.Patch.unwrap_or(0).saturating_add(1)),
		);

		let Major = Version::New(Consumer.Major.saturating_add(1), 0, None);

		for Provider in [Consumer.clone(), Minor, Patch, Major] {
			let ID = format!(
				"{}:{}:{}",
				Each.Name,
				Consumer.Text(),
				Provider.Text()
			);

			Out.push(CompatibilityCheckRow::From_Body(
				ID,
				Compatibility_Check {
					Dialect: Each.Name.clone(),

					Expected: Expected::Fn(&Consumer, &Provider),

					Consumer: Consumer.clone(),

					Provider,
				},
			));
		}
	}

	Out
}

use Composite::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};

use super::{
	Compatibility_Check::{
		CompatibilityCheckRow,
		CompatibilityCompatibility_Check as Compatibility_Check,
	},
	Expected,
};
